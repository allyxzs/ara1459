use ara1459::grafico::grafico_svg;
use ara1459::nucleo::{demo_json, demo_scenarios, evaluate, first_number, numbers_for, Conditions};
use ara1459::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
const PORT: u16 = 14590;
fn eval_json(c: &Conditions) -> Result<String, String> {
    let e = evaluate(c)?;
    let trig: Vec<String> = e.triggers.iter().map(|t| format!("\"{}\"", t)).collect();
    Ok(format!("{{\"kp\":{},\"wind_kms\":{},\"bz_nt\":{},\"score\":{},\"level\":\"{}\",\"triggers\":[{}]}}", c.kp, c.wind_kms, c.bz_nt, e.score, e.level, trig.join(",")))
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:14590");
    println!("ARA 1459 Space Weather Alerts at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut raw: Vec<u8> = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                match s.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        raw.extend_from_slice(&buf[..n]);
                        let text = String::from_utf8_lossy(&raw);
                        if let Some(pos) = text.find("\r\n\r\n") {
                            let head = text[..pos].to_lowercase();
                            let want: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                            if raw.len() >= pos + 4 + want { break; }
                        }
                    }
                }
            }
            let req = String::from_utf8_lossy(&raw).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or(""); let path = parts.next().unwrap_or("");
            let (code, ctype, body) = match (method, path) {
                ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
                ("GET", "/api/health") => (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1459\",\"porta\":{}}}", PORT)),
                ("GET", "/api/demo") => (200, "application/json", demo_json()),
                ("POST", "/api/evaluate") => {
                    let c = Conditions {
                        kp: first_number(&req, &["kp", "a"]).unwrap_or(0.0),
                        wind_kms: first_number(&req, &["wind_kms", "b"]).unwrap_or(0.0),
                        bz_nt: first_number(&req, &["bz_nt", "c"]).unwrap_or(0.0),
                    };
                    match eval_json(&c) { Ok(j) => (200, "application/json", j), Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)) }
                }
                _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
            };
            let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| x != "--lang" && !["en", "pt", "es"].contains(&x.as_str()) || x == "demo").collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "--version" => println!("ara1459 1.0.0"),
        "demo" => {
            println!("ARA 1459 — Space Weather Alerts (demo, 2026-12-18, fictional)");
            let mut hot = 0;
            for (name, c) in demo_scenarios() {
                let e = evaluate(&c).unwrap();
                if e.level == "ORANGE" || e.level == "RED" { hot += 1; }
                println!("- {:<14} Kp {:.1} · wind {:.0} km/s · Bz {:.0} nT · score {} · {}", name, c.kp, c.wind_kms, c.bz_nt, e.score, e.level);
            }
            println!("5 scenarios · highest score 100 · orange/red {}", hot);
        }
        "evaluate" => {
            let text = std::fs::read_to_string(&args[1]).expect("read example file");
            let kps = numbers_for(&text, "kp"); let winds = numbers_for(&text, "wind_kms"); let bzs = numbers_for(&text, "bz_nt");
            let rows: Vec<String> = kps.iter().zip(&winds).zip(&bzs).map(|((kp, w), bz)| {
                eval_json(&Conditions { kp: *kp, wind_kms: *w, bz_nt: *bz }).unwrap_or_else(|e| format!("{{\"error\":\"{}\"}}", e))
            }).collect();
            println!("{{\"evaluations\":[{}]}}", rows.join(","));
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, grafico_svg()).expect("write chart");
            println!("{}", out);
        }
        "serve" => serve(),
        _ => println!("Usage: ara1459 demo|evaluate <alerts.json>|grafico [path]|serve|--version [--lang en|pt|es]"),
    }
}
