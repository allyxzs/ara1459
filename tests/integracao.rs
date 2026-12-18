use ara1459::grafico::grafico_svg;
use ara1459::nucleo::{demo_json, evaluate, numbers_for, Conditions};
use ara1459::web::PAGE;
use std::collections::BTreeSet;
fn keys(block: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new(); let mut rest = block;
    while let Some(i) = rest.find("\"") {
        let tail = &rest[i + 1..];
        if let Some(j) = tail.find("\":\"") { out.insert(tail[..j].to_string()); rest = &tail[j + 3..]; } else { break; }
    }
    out
}
#[test]
fn levels_and_triggers() {
    let quiet = evaluate(&Conditions { kp: 1.7, wind_kms: 340.0, bz_nt: 2.0 }).unwrap();
    assert_eq!(quiet.level, "GREEN"); assert_eq!(quiet.score, 0);
    let cme = evaluate(&Conditions { kp: 6.3, wind_kms: 640.0, bz_nt: -14.0 }).unwrap();
    assert_eq!(cme.score, 68); assert_eq!(cme.level, "ORANGE"); assert_eq!(cme.triggers.len(), 3);
    let severe = evaluate(&Conditions { kp: 8.0, wind_kms: 820.0, bz_nt: -22.0 }).unwrap();
    assert_eq!(severe.score, 100); assert_eq!(severe.level, "RED");
    assert!(evaluate(&Conditions { kp: 10.0, wind_kms: 300.0, bz_nt: 0.0 }).is_err());
}
#[test]
fn demo_and_chart() {
    assert!(demo_json().contains("\"fictional\":true"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Severe storm"));
    assert_eq!(numbers_for("{\"kp\":6.3,\"kp\":1.7}", "kp"), vec![6.3, 1.7]);
}
#[test]
fn i18n_three_languages_same_keys() {
    let start = PAGE.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGE[start..].find(";let lang").unwrap() + start;
    let dict = &PAGE[start..end];
    let en = dict.split("\"pt\":{").next().unwrap().trim_start_matches("{\"en\":{");
    let rest = dict.split("\"pt\":{").nth(1).unwrap();
    let pt = rest.split("\"es\":{").next().unwrap();
    let es = rest.split("\"es\":{").nth(1).unwrap();
    assert_eq!(keys(en), keys(pt));
    assert_eq!(keys(pt), keys(es));
    for lang in ["en", "pt", "es"] { assert!(PAGE.contains(&format!("data-lang=\"{}\"", lang))); }
    assert!(PAGE.contains("localStorage"));
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(txt.contains(other), "{} missing {}", f, other); }
        assert!(txt.contains("assets/demo.gif"));
    }
}
