//! Sourdough starter core: feeding math, rise model, bake schedule.
use crate::json::{num, obj, text, Value};

#[derive(Debug, Clone)]
pub struct Plan {
    pub starter_g: f64,
    pub flour_g: f64,
    pub water_g: f64,
    pub total_g: f64,
    pub hydration_pct: f64,
    pub temp_c: f64,
    pub peak_hours: f64,
    pub peak_at: String,
    pub verdict: String,
    pub curve: Vec<(f64, f64)>, // (hours since feed, rise %)
    pub schedule: Vec<(String, String)>, // (clock, step)
}

fn req_num(req: &Value, key: &str) -> Result<f64, String> {
    req.get(key).and_then(|v| v.as_f64()).ok_or_else(|| format!("missing number: {}", key))
}
fn opt_num(req: &Value, key: &str, default: f64) -> f64 {
    req.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}
fn parse_clock(s: &str) -> Result<i64, String> {
    let mut it = s.split(':');
    let h: i64 = it.next().and_then(|x| x.parse().ok()).ok_or_else(|| format!("bad clock {}", s))?;
    let m: i64 = it.next().and_then(|x| x.parse().ok()).ok_or_else(|| format!("bad clock {}", s))?;
    if !(0..24).contains(&h) || !(0..60).contains(&m) { return Err(format!("bad clock {}", s)); }
    Ok(h * 60 + m)
}
fn fmt_clock(minutes: i64) -> String {
    let m = ((minutes % 1440) + 1440) % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// Hours to peak for a 1:flour:water feed. Baseline 6 h at 24 C for 1:2:2;
/// bigger feeds and colder kitchens stretch it (~2x per 10 C).
pub fn peak_hours(ratio_flour: f64, temp_c: f64) -> f64 {
    let ratio_factor = ((1.0 + ratio_flour) / 3.0).sqrt();
    let temp_factor = 2f64.powf((24.0 - temp_c) / 10.0);
    (6.0 * ratio_factor * temp_factor * 10.0).round() / 10.0
}

/// Logistic rise curve peaking (by construction) at peak_hours, max ~220%.
pub fn rise_pct(hours: f64, peak_h: f64) -> f64 {
    let x = (hours - peak_h * 0.72) / (peak_h * 0.22);
    let v = 220.0 / (1.0 + (-x).exp());
    (v * 10.0).round() / 10.0
}

pub fn demo_request() -> Value {
    obj(vec![
        ("starter_g", num(50.0)),
        ("ratio_flour", num(2.0)),
        ("ratio_water", num(2.0)),
        ("temp_c", num(24.0)),
        ("feed_at", text("08:00")),
        ("bake_at", text("18:00")),
        ("observed_rise_pct", num(180.0)),
        ("hours_since_feed", num(5.0)),
    ])
}

pub fn build_plan(req: &Value) -> Result<Plan, String> {
    let starter_g = req_num(req, "starter_g")?;
    let ratio_flour = opt_num(req, "ratio_flour", 2.0);
    let ratio_water = opt_num(req, "ratio_water", 2.0);
    let temp_c = opt_num(req, "temp_c", 24.0);
    if starter_g <= 0.0 || starter_g > 5000.0 { return Err("starter_g must be 1..5000".into()); }
    if ratio_flour <= 0.0 || ratio_flour > 20.0 || ratio_water <= 0.0 || ratio_water > 20.0 {
        return Err("ratios must be 0..20".into());
    }
    if !(0.0..=40.0).contains(&temp_c) { return Err("temp_c must be 0..40".into()); }
    let flour_g = (starter_g * ratio_flour * 10.0).round() / 10.0;
    let water_g = (starter_g * ratio_water * 10.0).round() / 10.0;
    let total_g = starter_g + flour_g + water_g;
    let hydration_pct = (water_g / flour_g * 1000.0).round() / 10.0;
    let peak_h = peak_hours(ratio_flour, temp_c);
    let feed_at = req.get("feed_at").and_then(|v| v.as_str()).unwrap_or("08:00");
    let feed_min = parse_clock(feed_at)?;
    let peak_at = fmt_clock(feed_min + (peak_h * 60.0).round() as i64);
    // verdict from observation, if provided
    let verdict = match (req.get("observed_rise_pct").and_then(|v| v.as_f64()),
                         req.get("hours_since_feed").and_then(|v| v.as_f64())) {
        (Some(rise), Some(hours)) => {
            if hours > peak_h * 1.35 { "past_peak".to_string() }
            else if rise >= 170.0 && hours >= peak_h * 0.7 { "ready".to_string() }
            else if hours >= peak_h * 0.7 && rise < 130.0 { "sluggish".to_string() }
            else { "rising".to_string() }
        }
        _ => "rising".to_string(),
    };
    let mut curve = Vec::new();
    let steps = 16;
    for i in 0..=steps {
        let h = peak_h * 1.6 * i as f64 / steps as f64;
        curve.push(((h * 10.0).round() / 10.0, rise_pct(h, peak_h)));
    }
    // bake schedule backwards from bake_at: bulk 4h + proof 1.5h + bake
    let mut schedule = Vec::new();
    if let Some(bake_at) = req.get("bake_at").and_then(|v| v.as_str()) {
        let bake_min = parse_clock(bake_at)?;
        let mix_min = bake_min - 90 - 240; // proof 1.5h, bulk 4h
        let feed_for_bake = mix_min - (peak_h * 60.0).round() as i64;
        schedule = vec![
            (fmt_clock(feed_for_bake), "feed starter".to_string()),
            (fmt_clock(mix_min), "mix dough (starter at peak)".to_string()),
            (fmt_clock(mix_min + 240), "shape, start proof".to_string()),
            (fmt_clock(bake_min), "bake".to_string()),
        ];
    }
    Ok(Plan { starter_g, flour_g, water_g, total_g, hydration_pct, temp_c,
              peak_hours: peak_h, peak_at, verdict, curve, schedule })
}

pub fn plan_json(p: &Plan) -> Value {
    obj(vec![
        ("starter_g", num(p.starter_g)),
        ("flour_g", num(p.flour_g)),
        ("water_g", num(p.water_g)),
        ("total_g", num(p.total_g)),
        ("hydration_pct", num(p.hydration_pct)),
        ("temp_c", num(p.temp_c)),
        ("peak_hours", num(p.peak_hours)),
        ("peak_at", text(&p.peak_at)),
        ("verdict", text(&p.verdict)),
        ("curve", Value::Arr(p.curve.iter().map(|(h, r)| obj(vec![
            ("hours", num(*h)), ("rise_pct", num(*r))])).collect())),
        ("schedule", Value::Arr(p.schedule.iter().map(|(c, s)| obj(vec![
            ("clock", text(c)), ("step", text(s))])).collect())),
    ])
}
