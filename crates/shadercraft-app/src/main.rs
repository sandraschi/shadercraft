//! ShaderCraft L3 Native Desktop Entry Point.
#![forbid(unsafe_code)]

mod app;
mod chat;
mod help_docs;
mod subapps;

use app::{Page, ShaderCraftApp};
use shadercraft_core::{default_db_path, Command, ShaderEngine, APP_VERSION};
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!(
            "ShaderCraft Desktop Studio v{APP_VERSION}\n\nUsage: shadercraft-app [OPTIONS]\n\nOptions:\n  --db <PATH>     Override SQLite database path\n  --light         Start in high-contrast Light theme\n  --page <NAME>   Initial page (graph, preview, pbr, presets, chat, help)\n  --smoke         Run non-interactive smoke verification and exit 0\n  -h, --help      Print help\n  -V, --version   Print version"
        );
        return Ok(());
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("shadercraft-app {APP_VERSION}");
        return Ok(());
    }

    let mut db_path: Option<PathBuf> = None;
    let mut start_page: Option<Page> = None;
    let start_light = args.iter().any(|a| a == "--light");
    let mut idx = 1;
    while idx < args.len() {
        if args[idx] == "--db" && idx + 1 < args.len() {
            db_path = Some(PathBuf::from(&args[idx + 1]));
            idx += 2;
        } else if args[idx] == "--page" && idx + 1 < args.len() {
            start_page = match args[idx + 1].to_ascii_lowercase().as_str() {
                "graph" => Some(Page::GraphEditor),
                "preview" => Some(Page::Preview),
                "pbr" => Some(Page::PbrMaps),
                "presets" => Some(Page::Presets),
                "chat" => Some(Page::Chat),
                "help" => Some(Page::Help),
                _ => None,
            };
            idx += 2;
        } else {
            idx += 1;
        }
    }
    let resolved_db = db_path.unwrap_or_else(default_db_path);

    if args.iter().any(|a| a == "--smoke" || a == "--smoke-test") {
        let mut eng = ShaderEngine::open_or_seed(&resolved_db).unwrap_or_default();
        let status = Command::Status
            .dispatch(&mut eng)
            .map_err(|e| eframe::Error::AppCreation(Box::new(e)))?;
        let stats = Command::EvalPreviewStats {
            graph_id: eng.active_graph.clone(),
            size: 64,
        }
        .dispatch(&mut eng)
        .map_err(|e| eframe::Error::AppCreation(Box::new(e)))?;
        let png = eng
            .render_png_bytes(&eng.active_graph.clone(), 64, "normal")
            .map_err(|e| eframe::Error::AppCreation(Box::new(e)))?;
        let _ = (status, stats, png.len());
        let _app = ShaderCraftApp::with_db_path(resolved_db);
        println!("[shadercraft] smoke ok");
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 800.0])
            .with_title(format!("ShaderCraft Studio v{APP_VERSION}")),
        ..Default::default()
    };

    eframe::run_native(
        "ShaderCraft Studio",
        options,
        Box::new(move |_cc| {
            let mut app = ShaderCraftApp::with_db_path(resolved_db);
            if start_light {
                app.dark_mode = false;
            }
            if let Some(p) = start_page {
                app.goto(p, 0);
            }
            Ok(Box::new(app))
        }),
    )
}
