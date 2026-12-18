//! Transparent local space-weather alert rules (illustrative thresholds).
#[derive(Debug, Clone, PartialEq)]
pub struct Conditions { pub kp: f64, pub wind_kms: f64, pub bz_nt: f64 }
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation { pub score: u32, pub level: &'static str, pub triggers: Vec<&'static str> }
pub fn evaluate(c: &Conditions) -> Result<Evaluation, String> {
    if !(0.0..=9.0).contains(&c.kp) { return Err("kp must be within 0..9".into()); }
    if !(0.0..=2000.0).contains(&c.wind_kms) { return Err("wind_kms must be within 0..2000".into()); }
    if !(-60.0..=60.0).contains(&c.bz_nt) { return Err("bz_nt must be within -60..60".into()); }
    let mut score = 0u32; let mut triggers = Vec::new();
    if c.kp >= 7.0 { score += 45; triggers.push("kp>=7 strong geomagnetic storm"); }
    else if c.kp >= 5.0 { score += 32; triggers.push("kp>=5 geomagnetic storm"); }
    else if c.kp >= 4.0 { score += 16; triggers.push("kp>=4 active conditions"); }
    if c.wind_kms >= 700.0 { score += 25; triggers.push("wind>=700 km/s fast stream"); }
    else if c.wind_kms >= 550.0 { score += 16; triggers.push("wind>=550 km/s elevated stream"); }
    else if c.wind_kms >= 450.0 { score += 8; triggers.push("wind>=450 km/s above average"); }
    if c.bz_nt <= -15.0 { score += 30; triggers.push("bz<=-15 nT strongly southward IMF"); }
    else if c.bz_nt <= -8.0 { score += 20; triggers.push("bz<=-8 nT southward IMF"); }
    else if c.bz_nt <= -4.0 { score += 10; triggers.push("bz<=-4 nT mildly southward IMF"); }
    let level = if score >= 70 { "RED" } else if score >= 45 { "ORANGE" } else if score >= 20 { "YELLOW" } else { "GREEN" };
    Ok(Evaluation { score, level, triggers })
}
pub fn demo_scenarios() -> Vec<(&'static str, Conditions)> {
    vec![
        ("Quiet Sun", Conditions { kp: 1.7, wind_kms: 340.0, bz_nt: 2.0 }),
        ("Fast stream", Conditions { kp: 4.3, wind_kms: 640.0, bz_nt: -3.0 }),
        ("CME arrival", Conditions { kp: 6.3, wind_kms: 640.0, bz_nt: -14.0 }),
        ("Severe storm", Conditions { kp: 8.0, wind_kms: 820.0, bz_nt: -22.0 }),
        ("Recovery", Conditions { kp: 3.0, wind_kms: 470.0, bz_nt: -5.0 }),
    ]
}
pub fn demo_json() -> String {
    let rows: Vec<String> = demo_scenarios().iter().map(|(name, c)| {
        let e = evaluate(c).unwrap();
        format!("{{\"name\":\"{}\",\"kp\":{},\"wind_kms\":{},\"bz_nt\":{},\"score\":{},\"level\":\"{}\"}}", name, c.kp, c.wind_kms, c.bz_nt, e.score, e.level)
    }).collect();
    let evals: Vec<Evaluation> = demo_scenarios().iter().map(|(_, c)| evaluate(c).unwrap()).collect();
    let max = evals.iter().map(|e| e.score).max().unwrap_or(0);
    let hot = evals.iter().filter(|e| e.level == "ORANGE" || e.level == "RED").count();
    let items: Vec<String> = demo_scenarios().iter().zip(&evals).map(|((n, _), e)| format!("{{\"label\":\"{}\",\"value\":{}}}", n, e.score)).collect();
    format!("{{\"reference_date\":\"2026-12-18\",\"fictional\":true,\"scenarios\":[{}],\"metrics\":[{},{},{}],\"items\":[{}]}}", rows.join(","), rows.len(), max, hot, items.join(","))
}
/// Extract every `"key": number` occurrence, in order (tiny stdlib-only JSON helper).
pub fn numbers_for(text: &str, key: &str) -> Vec<f64> {
    let pat = format!("\"{}\"", key); let mut out = Vec::new(); let mut rest = text;
    while let Some(i) = rest.find(&pat) {
        let after = &rest[i + pat.len()..];
        if let Some(colon) = after.find(':') {
            let tail = after[colon + 1..].trim_start();
            let end = tail.find(|ch: char| !(ch.is_ascii_digit() || ch == '-' || ch == '.' || ch == 'e' || ch == 'E' || ch == '+')).unwrap_or(tail.len());
            if let Ok(v) = tail[..end].parse::<f64>() { out.push(v); }
        }
        rest = &rest[i + pat.len()..];
    }
    out
}
pub fn first_number(text: &str, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| numbers_for(text, k).into_iter().next())
}
