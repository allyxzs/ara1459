use crate::nucleo::{demo_scenarios, evaluate};
pub fn grafico_svg() -> String {
    let mut bars = String::new();
    for (i, (name, c)) in demo_scenarios().iter().enumerate() {
        let e = evaluate(c).unwrap();
        let h = 20.0 + e.score as f64 * 2.0;
        let x = 60 + i * 128;
        let color = match e.level { "RED" => "#f87171", "ORANGE" => "#fb923c", "YELLOW" => "#facc15", _ => "#22c55e" };
        bars.push_str(&format!("<rect x=\"{}\" y=\"{:.1}\" width=\"72\" height=\"{:.1}\" rx=\"12\" fill=\"{}\"/><text x=\"{}\" y=\"326\" text-anchor=\"middle\" fill=\"#cbd5e1\" font-size=\"13\">{}</text><text x=\"{}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#eef4ff\" font-size=\"15\" font-weight=\"700\">{}</text>", x, 300.0 - h, h, color, x + 36, name, x + 36, 288.0 - h, e.score));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 360\"><rect width=\"720\" height=\"360\" fill=\"#070b12\"/><text x=\"36\" y=\"48\" fill=\"#eef4ff\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"700\">ARA 1459 — Space Weather Alerts (demo)</text><text x=\"36\" y=\"76\" fill=\"#94a3b8\" font-family=\"sans-serif\" font-size=\"14\">Fictional scenarios · bar = alert score 0-100</text>{}</svg>\n", bars)
}
