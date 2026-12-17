use crate::nucleo::{monitor, Material};

pub fn material_color(material: &str) -> &'static str {
    match material {
        "paper" => "#38bdf8",
        "plastic" => "#facc15",
        "glass" => "#2dd4bf",
        _ => "#a78bfa",
    }
}

/// Recycling rate bars per material with a target tick, deterministic byte-for-byte.
pub fn chart_svg(materials: &[Material]) -> String {
    let s = monitor(materials).expect("demo materials are valid");
    // Chart keeps the classic line order paper/plastic/glass/metal.
    let order = ["paper", "plastic", "glass", "metal"];
    let mut rows: Vec<_> = s.reports.iter().collect();
    rows.sort_by_key(|r| order.iter().position(|m| *m == r.material).unwrap_or(9));
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Recycling rate by material vs target\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#06130b\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1055 — Recycling rate by material vs target (%)</text>\n");
    for (i, r) in rows.iter().enumerate() {
        let y = 86 + i * 76;
        let w = r.rate / 100.0 * 500.0;
        let tx = 240.0 + r.target_rate / 100.0 * 500.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#bbf7d0\">{}</text>",
            y + 26, r.material
        ));
        out.push_str(&format!(
            "<rect x=\"240\" y=\"{}\" width=\"500\" height=\"38\" rx=\"10\" fill=\"#ffffff\" fill-opacity=\"0.08\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"240\" y=\"{}\" width=\"{:.1}\" height=\"38\" rx=\"10\" fill=\"{}\"/>",
            y, w, material_color(&r.material)
        ));
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{}\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#3ddc84\" stroke-width=\"4\"/>",
            tx, y - 6, tx, y + 44
        ));
        out.push_str(&format!(
            "<text x=\"752\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1}% / {:.0}%</text>\n",
            y + 26, r.rate, r.target_rate
        ));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"424\" font-family=\"monospace\" font-size=\"15\" fill=\"#86efac\">overall {:.2}% · weighted contamination {:.2}% · {} alerts · green tick = target</text>\n",
        s.overall_rate, s.weighted_contamination, s.alert_count
    ));
    out.push_str("</svg>\n");
    out
}
