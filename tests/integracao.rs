use ara1055::grafico::chart_svg;
use ara1055::json::parse_materials;
use ara1055::nucleo::{
    alerts_for, canonical, contamination_band, demo_materials, monitor, rate, recommendation,
    status, summary_json, Material,
};
use ara1055::web::PAGE;
use std::collections::BTreeSet;

fn mat(material: &str, collected: f64, recycled: f64, target: f64, contamination: f64) -> Material {
    Material {
        material: material.into(),
        collected_kg: collected,
        recycled_kg: recycled,
        target_rate: target,
        contamination,
    }
}

#[test]
fn demo_weighted_summary() {
    let s = monitor(&demo_materials()).unwrap();
    assert_eq!(s.count, 4);
    assert_eq!(s.total_collected_kg, 10000.0);
    assert_eq!(s.total_recycled_kg, 7505.0);
    assert_eq!(s.overall_rate, 75.05);
    assert_eq!(s.weighted_contamination, 7.53);
    assert_eq!(s.on_target, 3);
    assert_eq!(s.alert_count, 2);
    assert_eq!(s.worst_gap_material, "plastic");
    // Worst gap first on the line.
    assert_eq!(s.reports[0].material, "plastic");
    assert_eq!(s.reports[0].rate, 55.0);
    assert_eq!(s.reports[0].gap, -10.0);
    assert_eq!(s.reports[0].status, "near");
}

#[test]
fn rates_status_and_bands() {
    assert_eq!(rate(4200.0, 3360.0), 80.0);
    assert_eq!(rate(0.0, 0.0), 0.0);
    assert_eq!(status(80.0, 75.0), "on_target");
    assert_eq!(status(75.0, 75.0), "on_target");
    assert_eq!(status(66.0, 75.0), "near");
    assert_eq!(status(60.0, 75.0), "below");
    assert_eq!(contamination_band(8.0), "ok");
    assert_eq!(contamination_band(14.0), "moderate");
    assert_eq!(contamination_band(20.0), "high");
}

#[test]
fn alerts_and_recommendations() {
    let plastic = mat("plastic", 2800.0, 1540.0, 65.0, 14.0);
    assert_eq!(alerts_for(&plastic), vec!["below_target", "moderate_contamination"]);
    assert_eq!(recommendation(&plastic), "sorting_training");
    let dirty = mat("glass", 100.0, 90.0, 80.0, 22.0);
    assert_eq!(alerts_for(&dirty), vec!["high_contamination"]);
    assert_eq!(recommendation(&dirty), "audit_loads");
    let clean_low = mat("metal", 100.0, 50.0, 85.0, 2.0);
    assert_eq!(recommendation(&clean_low), "collection_campaign");
    let good = mat("paper", 100.0, 90.0, 75.0, 2.0);
    assert!(alerts_for(&good).is_empty());
    assert_eq!(recommendation(&good), "keep_pace");
}

#[test]
fn canonical_names_pt_es() {
    assert_eq!(canonical("papel"), Some("paper"));
    assert_eq!(canonical("plástico"), Some("plastic"));
    assert_eq!(canonical("vidro"), Some("glass"));
    assert_eq!(canonical("metal"), Some("metal"));
    assert_eq!(canonical("wood"), None);
}

#[test]
fn errors() {
    assert!(monitor(&[]).is_err());
    assert!(monitor(&[mat("paper", 0.0, 0.0, 75.0, 5.0)]).is_err());
    assert!(monitor(&[mat("paper", 100.0, 120.0, 75.0, 5.0)]).is_err());
    assert!(monitor(&[mat("paper", 100.0, 50.0, 101.0, 5.0)]).is_err());
    assert!(monitor(&[mat("paper", 100.0, 50.0, 75.0, -1.0)]).is_err());
    assert!(monitor(&[mat("wood", 100.0, 50.0, 75.0, 5.0)]).is_err());
    assert!(parse_materials("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/materiais.json").unwrap();
    let materials = parse_materials(&raw).unwrap();
    assert_eq!(materials.len(), 4);
    let s = monitor(&materials).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"overall_rate\":75.05"), "{json}");
    assert!(json.contains("\"worst_gap_material\":\"plastic\""));
    assert!(json.contains("\"moderate_contamination\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_materials()), chart_svg(&demo_materials()));
    let svg = chart_svg(&demo_materials());
    for needle in ["paper", "plastic", "glass", "metal", "#3ddc84", "75.05%"] {
        assert!(svg.contains(needle), "missing {needle}");
    }
}

/// Extract dictionary keys from one `lang:{...}` block of the page.
fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\n{lang}:{{")).unwrap() + lang.len() + 2;
    let rest = &PAGE[start..];
    // Block ends at the closing "}," or "}}" on its own line end.
    let end = rest.find("},\n").or_else(|| rest.find("}};")).unwrap();
    let block = &rest[..end];
    let bytes: Vec<char> = block.chars().collect();
    let mut keys = BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() {
        if (bytes[i] == '{' || bytes[i] == ',') && i + 1 < bytes.len() {
            let mut j = i + 1;
            let mut key = String::new();
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == '_') {
                key.push(bytes[j]);
                j += 1;
            }
            if !key.is_empty() && j + 1 < bytes.len() && bytes[j] == ':' && bytes[j + 1] == '"' {
                keys.insert(key);
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page_same_keys() {
    for needle in [
        "localStorage", "ara1055-lang", "data-lang=\"en\"", "data-lang=\"pt\"",
        "data-lang=\"es\"", "||\"en\"", "#3ddc84",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    let pt = dict_keys("pt");
    let es = dict_keys("es");
    assert!(en.len() >= 35, "only {} keys", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for key in ["title", "flow", "alerts", "paper", "plastic", "glass", "metal", "limits"] {
        assert!(en.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "10550"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
