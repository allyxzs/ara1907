use ara1907::grafico::grafico_svg;
use ara1907::json;
use ara1907::nucleo::{build_plan, demo_request, Plan};
use ara1907::web;
use std::process::exit;

fn print_plan(p: &Plan) {
    println!("feed {}g starter + {}g flour + {}g water = {}g total · hydration {}% · {} C",
        p.starter_g, p.flour_g, p.water_g, p.total_g, p.hydration_pct, p.temp_c);
    println!("peak in ~{}h (at {}) · verdict {}", p.peak_hours, p.peak_at, p.verdict);
    for (h, r) in p.curve.iter().step_by(4) {
        println!("  +{}h rise {}%", h, r);
    }
    for (clock, step) in &p.schedule {
        println!("{} {}", clock, step);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1907 1.0.0"),
            "demo" => {
                println!("ARA 1907 — Sourdough Starter Tracker (demo, 2026-12-18)");
                print_plan(&build_plan(&demo_request())?);
            }
            "plan" => {
                let file = args.get(1).ok_or("usage: ara1907 plan exemplo/levain.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                print_plan(&build_plan(&json::parse(&raw)?)?);
            }
            "grafico" => {
                let svg = grafico_svg(&build_plan(&demo_request())?);
                if let Some(path) = args.get(1) {
                    std::fs::write(path, &svg).map_err(|e| e.to_string())?;
                    println!("grafico written to {}", path);
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1907 [demo|plan <file>|grafico [path]|serve|--version]".into()),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
