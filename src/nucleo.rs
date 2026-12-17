//! Core of ARA 1055 Recycling Monitor: recycling rate per material vs target,
//! contamination alerts and a mass-weighted summary.

#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub material: String, // paper | plastic | glass | metal (canonical)
    pub collected_kg: f64,
    pub recycled_kg: f64,
    pub target_rate: f64,    // percent 0..=100
    pub contamination: f64,  // percent 0..=100
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialReport {
    pub material: String,
    pub collected_kg: f64,
    pub recycled_kg: f64,
    pub target_rate: f64,
    pub contamination: f64,
    pub rate: f64, // recycled / collected, percent
    pub gap: f64,  // rate - target, percentage points
    pub status: &'static str, // on_target | near | below
    pub alerts: Vec<&'static str>,
    pub recommendation: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub total_collected_kg: f64,
    pub total_recycled_kg: f64,
    pub overall_rate: f64,            // mass-weighted
    pub weighted_contamination: f64,  // weighted by collected mass
    pub on_target: usize,
    pub alert_count: usize,
    pub worst_gap_material: String,
    pub reports: Vec<MaterialReport>,
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn rate(collected_kg: f64, recycled_kg: f64) -> f64 {
    if collected_kg <= 0.0 {
        return 0.0;
    }
    round2(recycled_kg / collected_kg * 100.0)
}

pub fn status(rate: f64, target_rate: f64) -> &'static str {
    if rate >= target_rate {
        "on_target"
    } else if rate >= target_rate - 10.0 {
        "near"
    } else {
        "below"
    }
}

/// Contamination band: ok (<=8%), moderate (<=15%), high (>15%).
pub fn contamination_band(contamination: f64) -> &'static str {
    if contamination > 15.0 {
        "high"
    } else if contamination > 8.0 {
        "moderate"
    } else {
        "ok"
    }
}

pub fn alerts_for(m: &Material) -> Vec<&'static str> {
    let mut out = Vec::new();
    if rate(m.collected_kg, m.recycled_kg) < m.target_rate {
        out.push("below_target");
    }
    match contamination_band(m.contamination) {
        "high" => out.push("high_contamination"),
        "moderate" => out.push("moderate_contamination"),
        _ => {}
    }
    out
}

pub fn recommendation(m: &Material) -> &'static str {
    match contamination_band(m.contamination) {
        "high" => "audit_loads",
        "moderate" => "sorting_training",
        _ if rate(m.collected_kg, m.recycled_kg) < m.target_rate => "collection_campaign",
        _ => "keep_pace",
    }
}

pub fn canonical(name: &str) -> Option<&'static str> {
    match name.to_lowercase().as_str() {
        "paper" | "papel" => Some("paper"),
        "plastic" | "plastico" | "plástico" => Some("plastic"),
        "glass" | "vidro" => Some("glass"),
        "metal" => Some("metal"),
        _ => None,
    }
}

pub fn monitor(materials: &[Material]) -> Result<Summary, String> {
    if materials.is_empty() {
        return Err("no materials".into());
    }
    let mut reports = Vec::new();
    for m in materials {
        let canon = canonical(&m.material)
            .ok_or_else(|| format!("unknown material {}", m.material))?;
        if m.collected_kg <= 0.0 {
            return Err(format!("collected_kg must be > 0 for {canon}"));
        }
        if m.recycled_kg < 0.0 || m.recycled_kg > m.collected_kg {
            return Err(format!("recycled_kg out of range for {canon}"));
        }
        if !(0.0..=100.0).contains(&m.target_rate) {
            return Err(format!("target_rate out of 0..100 for {canon}"));
        }
        if !(0.0..=100.0).contains(&m.contamination) {
            return Err(format!("contamination out of 0..100 for {canon}"));
        }
        let r = rate(m.collected_kg, m.recycled_kg);
        reports.push(MaterialReport {
            material: canon.to_string(),
            collected_kg: m.collected_kg,
            recycled_kg: m.recycled_kg,
            target_rate: m.target_rate,
            contamination: m.contamination,
            rate: r,
            gap: round2(r - m.target_rate),
            status: status(r, m.target_rate),
            alerts: alerts_for(m),
            recommendation: recommendation(m),
        });
    }
    // Worst gap first: the sorting line shows what needs attention first.
    reports.sort_by(|a, b| a.gap.partial_cmp(&b.gap).unwrap());
    let total_collected: f64 = reports.iter().map(|r| r.collected_kg).sum();
    let total_recycled: f64 = reports.iter().map(|r| r.recycled_kg).sum();
    let weighted_contamination = round2(
        reports.iter().map(|r| r.contamination * r.collected_kg).sum::<f64>() / total_collected,
    );
    Ok(Summary {
        count: reports.len(),
        total_collected_kg: round2(total_collected),
        total_recycled_kg: round2(total_recycled),
        overall_rate: rate(total_collected, total_recycled),
        weighted_contamination,
        on_target: reports.iter().filter(|r| r.status == "on_target").count(),
        alert_count: reports.iter().map(|r| r.alerts.len()).sum(),
        worst_gap_material: reports[0].material.clone(),
        reports,
    })
}

pub fn demo_materials() -> Vec<Material> {
    vec![
        Material { material: "paper".into(), collected_kg: 4200.0, recycled_kg: 3360.0, target_rate: 75.0, contamination: 6.0 },
        Material { material: "plastic".into(), collected_kg: 2800.0, recycled_kg: 1540.0, target_rate: 65.0, contamination: 14.0 },
        Material { material: "glass".into(), collected_kg: 1900.0, recycled_kg: 1615.0, target_rate: 80.0, contamination: 4.0 },
        Material { material: "metal".into(), collected_kg: 1100.0, recycled_kg: 990.0, target_rate: 85.0, contamination: 3.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .reports
        .iter()
        .map(|r| {
            let alerts: Vec<String> = r.alerts.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"material\":\"{}\",\"collected_kg\":{},\"recycled_kg\":{},\"rate\":{},\"target_rate\":{},\"gap\":{},\"contamination\":{},\"status\":\"{}\",\"alerts\":[{}],\"recommendation\":\"{}\"}}",
                crate::json::escape(&r.material), r.collected_kg, r.recycled_kg, r.rate,
                r.target_rate, r.gap, r.contamination, r.status, alerts.join(","), r.recommendation
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1055\",\"date\":\"2026-12-17\",\"count\":{},\"total_collected_kg\":{},\"total_recycled_kg\":{},\"overall_rate\":{},\"weighted_contamination\":{},\"on_target\":{},\"alert_count\":{},\"worst_gap_material\":\"{}\",\"materials\":[{}]}}",
        s.count, s.total_collected_kg, s.total_recycled_kg, s.overall_rate,
        s.weighted_contamination, s.on_target, s.alert_count,
        crate::json::escape(&s.worst_gap_material), items.join(",")
    )
}
