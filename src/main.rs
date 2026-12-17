use ara1055::grafico::chart_svg;
use ara1055::json::parse_materials;
use ara1055::nucleo::{demo_materials, monitor, summary_json, Summary};
use ara1055::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn mat_name(material: &str, lang: &str) -> &'static str {
    match (material, lang) {
        ("paper", "pt") => "Papel",
        ("plastic", "pt") => "Plástico",
        ("glass", "pt") => "Vidro",
        ("metal", "pt") => "Metal",
        ("paper", "es") => "Papel",
        ("plastic", "es") => "Plástico",
        ("glass", "es") => "Vidrio",
        ("metal", "es") => "Metal",
        ("paper", _) => "Paper",
        ("plastic", _) => "Plastic",
        ("glass", _) => "Glass",
        _ => "Metal",
    }
}

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1055 — Monitor de Reciclagem (demo, 2026-12-17)",
        "es" => "ARA 1055 — Monitor de Reciclaje (demo, 2026-12-17)",
        _ => "ARA 1055 — Recycling Monitor (demo, 2026-12-17)",
    };
    println!("{}", title);
    for r in &s.reports {
        println!(
            "- {:<8} rate {:>6.2}% target {:>5.1}% gap {:>+6.2} contamination {:>4.1}% {:<9} alerts [{}] -> {}",
            mat_name(&r.material, lang), r.rate, r.target_rate, r.gap, r.contamination,
            r.status, r.alerts.join(", "), r.recommendation
        );
    }
    println!(
        "{} materials · collected {:.0} kg · recycled {:.0} kg · overall rate {:.2}% · weighted contamination {:.2}% · {}/{} on target · {} alerts · worst gap {}",
        s.count, s.total_collected_kg, s.total_recycled_kg, s.overall_rate,
        s.weighted_contamination, s.on_target, s.count, s.alert_count,
        mat_name(&s.worst_gap_material, lang)
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10550").expect("bind 127.0.0.1:10550");
    println!("ARA 1055 Recycling Monitor at http://127.0.0.1:10550");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1055\",\"porta\":10550}");
        } else if first.starts_with("GET /api/demo") {
            let s = monitor(&demo_materials()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/monitor") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_materials(body).and_then(|m| monitor(&m)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1055 1.0.0"),
        "demo" => show(&monitor(&demo_materials()).unwrap(), lang),
        "monitor" | "monitorar" => {
            let path = args.get(1).expect("usage: ara1055 monitor exemplo/materiais.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let materials = parse_materials(&raw).expect("parse materials");
            show(&monitor(&materials).expect("monitor"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_materials())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | monitor <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
