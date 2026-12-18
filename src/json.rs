//! Minimal JSON value, parser and serializer (std only).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(BTreeMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self { Value::Obj(m) => m.get(key), _ => None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self { Value::Num(n) => Some(*n), _ => None }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
    pub fn to_json(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", *n as i64) }
                else { format!("{:.4}", n).trim_end_matches('0').trim_end_matches('.').to_string() }
            }
            Value::Str(s) => format!("\"{}\"", escape(s)),
            Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.to_json()).collect::<Vec<_>>().join(",")),
            Value::Obj(m) => format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("\"{}\":{}", escape(k), v.to_json()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
pub fn num(n: f64) -> Value { Value::Num(n) }
pub fn text(s: &str) -> Value { Value::Str(s.to_string()) }

struct Parser<'a> { bytes: &'a [u8], pos: usize }

pub fn parse(input: &str) -> Result<Value, String> {
    let mut p = Parser { bytes: input.as_bytes(), pos: 0 };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.pos != p.bytes.len() { return Err("trailing characters in JSON".into()); }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Result<u8, String> {
        self.bytes.get(self.pos).copied().ok_or_else(|| "unexpected end of JSON".to_string())
    }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'{' => {
                self.pos += 1;
                let mut map = BTreeMap::new();
                self.ws();
                if self.peek()? == b'}' { self.pos += 1; return Ok(Value::Obj(map)); }
                loop {
                    self.ws();
                    let key = match self.value()? {
                        Value::Str(s) => s,
                        _ => return Err("object key must be a string".into()),
                    };
                    self.ws();
                    if self.peek()? != b':' { return Err("expected ':' in object".into()); }
                    self.pos += 1;
                    self.ws();
                    let val = self.value()?;
                    map.insert(key, val);
                    self.ws();
                    match self.peek()? {
                        b',' => { self.pos += 1; }
                        b'}' => { self.pos += 1; return Ok(Value::Obj(map)); }
                        _ => return Err("expected ',' or '}' in object".into()),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut arr = Vec::new();
                self.ws();
                if self.peek()? == b']' { self.pos += 1; return Ok(Value::Arr(arr)); }
                loop {
                    self.ws();
                    arr.push(self.value()?);
                    self.ws();
                    match self.peek()? {
                        b',' => { self.pos += 1; }
                        b']' => { self.pos += 1; return Ok(Value::Arr(arr)); }
                        _ => return Err("expected ',' or ']' in array".into()),
                    }
                }
            }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => self.literal("true", Value::Bool(true)),
            b'f' => self.literal("false", Value::Bool(false)),
            b'n' => self.literal("null", Value::Null),
            _ => self.number(),
        }
    }
    fn literal(&mut self, word: &str, v: Value) -> Result<Value, String> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(v)
        } else { Err(format!("invalid literal, expected {}", word)) }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
            self.pos += 1;
        }
        if start == self.pos { return Err("invalid JSON value".into()); }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| e.to_string())?
            .parse::<f64>()
            .map(Value::Num)
            .map_err(|e| e.to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.pos += 1; // opening quote
        let mut out = String::new();
        loop {
            let c = self.peek()?;
            self.pos += 1;
            match c {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = self.peek()?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4).ok_or("bad \\u escape")?,
                            ).map_err(|e| e.to_string())?;
                            let code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                            self.pos += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("bad escape in string".into()),
                    }
                }
                _ => {
                    // copy full UTF-8 char
                    let start = self.pos - 1;
                    let mut end = self.pos;
                    while end < self.bytes.len() && (self.bytes[end] & 0xC0) == 0x80 { end += 1; }
                    out.push_str(std::str::from_utf8(&self.bytes[start..end]).map_err(|e| e.to_string())?);
                    self.pos = end;
                }
            }
        }
    }
}
