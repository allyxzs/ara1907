use ara1907::grafico::grafico_svg;
use ara1907::json;
use ara1907::nucleo::{build_plan, demo_request, peak_hours, rise_pct};
use ara1907::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_feeding_math_and_peak() {
    let p = build_plan(&demo_request()).unwrap();
    assert_eq!(p.flour_g, 100.0);
    assert_eq!(p.water_g, 100.0);
    assert_eq!(p.total_g, 250.0);
    assert_eq!(p.hydration_pct, 100.0);
    assert_eq!(p.peak_hours, 6.0);
    assert_eq!(p.peak_at, "14:00");
    assert_eq!(p.verdict, "ready");
    assert_eq!(p.schedule.len(), 4);
    assert_eq!(p.schedule[3].0, "18:00");
}

#[test]
fn colder_and_bigger_feed_peak_later() {
    assert!(peak_hours(2.0, 14.0) > peak_hours(2.0, 24.0));
    assert!(peak_hours(5.0, 24.0) > peak_hours(1.0, 24.0));
    assert!(rise_pct(6.0, 6.0) > rise_pct(2.0, 6.0));
    assert!(rise_pct(0.0, 6.0) < 40.0);
}

#[test]
fn verdicts_past_peak_and_sluggish() {
    let past = json::parse(r#"{"starter_g":50,"observed_rise_pct":150,"hours_since_feed":11}"#).unwrap();
    assert_eq!(build_plan(&past).unwrap().verdict, "past_peak");
    let slow = json::parse(r#"{"starter_g":50,"observed_rise_pct":105,"hours_since_feed":5}"#).unwrap();
    assert_eq!(build_plan(&slow).unwrap().verdict, "sluggish");
}

#[test]
fn example_file_matches_demo() {
    let raw = std::fs::read_to_string("exemplo/levain.json").unwrap();
    let p = build_plan(&json::parse(&raw).unwrap()).unwrap();
    assert_eq!(p.total_g, 250.0);
}

#[test]
fn validation_and_json_roundtrip() {
    assert!(build_plan(&json::parse(r#"{"starter_g":0}"#).unwrap()).is_err());
    assert!(build_plan(&json::parse(r#"{"starter_g":50,"temp_c":99}"#).unwrap()).is_err());
    assert!(json::parse("{bad").is_err());
    let v = json::parse(r#"{"a":[1,2.5,"xç",true,null]}"#).unwrap();
    assert_eq!(json::parse(&v.to_json()).unwrap(), v);
}

#[test]
fn grafico_deterministic() {
    let p = build_plan(&demo_request()).unwrap();
    let a = grafico_svg(&p);
    assert_eq!(a, grafico_svg(&p));
    assert!(a.contains("<svg") && a.contains("peak 6.0h"));
}

fn dict_keys(segment: &str) -> BTreeSet<String> {
    // keys of a flat {"k":"v",...} segment: quoted token followed by ':'
    let mut keys = BTreeSet::new();
    let chars: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < chars.len() && chars[j] != '"' {
                if chars[j] == '\\' { j += 1; }
                if j < chars.len() { s.push(chars[j]); j += 1; }
            }
            if j + 1 < chars.len() && chars[j + 1] == ':' && !s.is_empty() {
                keys.insert(s);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn trilingual_page_same_keys_and_readmes() {
    let start = PAGE.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGE[start..].find(";\nlet lang").unwrap() + start;
    let dict = &PAGE[start..end];
    let en_at = dict.find("\"en\":").unwrap();
    let pt_at = dict.find("\"pt\":").unwrap();
    let es_at = dict.find("\"es\":").unwrap();
    let mut en = dict_keys(&dict[en_at..pt_at]); en.remove("en");
    let mut pt = dict_keys(&dict[pt_at..es_at]); pt.remove("pt");
    let mut es = dict_keys(&dict[es_at..]); es.remove("es");
    assert!(en.len() >= 15, "en keys: {:?}", en);
    assert_eq!(en, pt);
    assert_eq!(en, es);
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{}\"", lang)));
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara1907-lang\")"));
    assert!(PAGE.contains("||\"en\""));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for g in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(g), "{} links {}", f, g);
        }
        assert!(txt.contains("assets/demo.gif"));
    }
}
