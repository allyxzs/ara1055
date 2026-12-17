//! Minimal JSON helpers (no external crates): parse material objects, escape strings.
use crate::nucleo::Material;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"materials":[{...}, ...]} (also accepts a bare array).
pub fn parse_materials(input: &str) -> Result<Vec<Material>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(material) = field_str(obj, "material") {
                            out.push(Material {
                                material,
                                collected_kg: field_num(obj, "collected_kg")
                                    .ok_or("missing collected_kg")?,
                                recycled_kg: field_num(obj, "recycled_kg")
                                    .ok_or("missing recycled_kg")?,
                                target_rate: field_num(obj, "target_rate")
                                    .ok_or("missing target_rate")?,
                                contamination: field_num(obj, "contamination")
                                    .ok_or("missing contamination")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no materials found".into());
    }
    Ok(out)
}
