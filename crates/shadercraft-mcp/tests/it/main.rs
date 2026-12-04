//! Binary-level smoke suite for `shadercraft-mcp`: CLI status output and
//! a live MCP `2026-07-28` initialize roundtrip over stdio.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn temp_path(prefix: &str, ext: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("{prefix}_{}{ext}", std::process::id()));
    p
}

#[test]
fn cli_status_reports_shadercraft_ready() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let db = temp_path("shader_mcp_it", ".db");
    let out = Command::new(exe)
        .args(["--db", &db.display().to_string(), "status"])
        .output();
    assert!(out.is_ok());
    if let Ok(o) = out {
        assert!(o.status.success());
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        assert!(text.contains("shadercraft"));
        assert!(text.contains("ready"));
    }
    let _ = std::fs::remove_file(&db);
}

#[test]
fn mcp_server_answers_initialize_over_stdio() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let read_root = std::env::temp_dir();
    let write_root = temp_path("shader_mcp_it_roots", "");
    let _ = std::fs::create_dir_all(&write_root);
    let db = temp_path("shader_mcp_it_mcp", ".db");
    let child = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--mcp",
            "--automation-read-root",
            &read_root.display().to_string(),
            "--automation-write-root",
            &write_root.display().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    assert!(child.is_ok());
    if let Ok(mut kid) = child {
        let req = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n";
        if let Some(stdin) = kid.stdin.as_mut() {
            let _ = stdin.write_all(req.as_bytes());
            let _ = stdin.flush();
        }
        if let Some(stdout) = kid.stdout.take() {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            let got = reader.read_line(&mut line);
            assert!(got.is_ok());
            assert!(line.contains("2026-07-28"));
            assert!(line.contains("shadercraft-mcp"));
        }
        let _ = kid.kill();
        let _ = kid.wait();
    }
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_dir_all(&write_root);
}

#[test]
fn mcp_server_refuses_to_start_without_roots() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let out = Command::new(exe).args(["--mcp"]).output();
    assert!(out.is_ok());
    if let Ok(o) = out {
        assert!(!o.status.success());
        let text = String::from_utf8_lossy(&o.stderr).into_owned();
        assert!(text.contains("automation"));
    }
}

#[test]
fn cli_json_status_outputs_valid_json() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let db = temp_path("shader_mcp_json_status", ".db");
    let out = Command::new(exe)
        .args(["--db", &db.display().to_string(), "--json", "status"])
        .output();
    assert!(out.is_ok());
    if let Ok(o) = out {
        assert!(o.status.success());
        let parsed: Result<serde_json::Value, _> = serde_json::from_slice(&o.stdout);
        assert!(parsed.is_ok());
        if let Ok(v) = parsed {
            assert_eq!(v.get("status").and_then(|s| s.as_str()), Some("ready"));
        }
    }
    let _ = std::fs::remove_file(&db);
}

#[test]
fn cli_list_presets_lists_all_four_presets() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let db = temp_path("shader_mcp_presets", ".db");
    let out = Command::new(exe)
        .args(["--db", &db.display().to_string(), "--json", "list-presets"])
        .output();
    assert!(out.is_ok());
    if let Ok(o) = out {
        assert!(o.status.success());
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        for p in ["brushed_metal", "mossy_stone", "lava", "blue_marble"] {
            assert!(text.contains(p), "missing preset {p}");
        }
    }
    let _ = std::fs::remove_file(&db);
}

#[test]
fn cli_load_preset_and_eval_preview_stats() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let db = temp_path("shader_mcp_eval", ".db");
    let load = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--json",
            "load-preset",
            "--preset",
            "lava",
        ])
        .output();
    assert!(load.is_ok());
    if let Ok(o) = load {
        assert!(o.status.success());
    }
    let stats = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--json",
            "eval-preview-stats",
            "--size",
            "64",
        ])
        .output();
    assert!(stats.is_ok());
    if let Ok(o) = stats {
        assert!(o.status.success());
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        assert!(text.contains("mean"));
    }
    let _ = std::fs::remove_file(&db);
}

#[test]
fn cli_render_png_writes_valid_png_file() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let db = temp_path("shader_mcp_render", ".db");
    let write_root = temp_path("shader_mcp_render_dir", "");
    let _ = std::fs::create_dir_all(&write_root);
    let out_png = write_root.join("test_normal.png");
    let out = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--automation-read-root",
            &write_root.display().to_string(),
            "--automation-write-root",
            &write_root.display().to_string(),
            "render-png",
            "--map",
            "normal",
            "--size",
            "64",
            "--out",
            &out_png.display().to_string(),
        ])
        .output();
    assert!(out.is_ok());
    if let Ok(o) = out {
        assert!(o.status.success());
        let bytes = std::fs::read(&out_png).unwrap_or_default();
        assert!(bytes.len() > 8);
        assert_eq!(&bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_dir_all(&write_root);
}

#[test]
fn cli_export_pbr_set_writes_five_png_files() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let db = temp_path("shader_mcp_pbr", ".db");
    let write_root = temp_path("shader_mcp_pbr_dir", "");
    let _ = std::fs::create_dir_all(&write_root);
    let pbr_dir = write_root.join("pbr_out");
    let out = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--automation-read-root",
            &write_root.display().to_string(),
            "--automation-write-root",
            &write_root.display().to_string(),
            "export-pbr-set",
            "--size",
            "64",
            "--out-dir",
            &pbr_dir.display().to_string(),
        ])
        .output();
    assert!(out.is_ok());
    if let Ok(o) = out {
        assert!(o.status.success());
        let count = std::fs::read_dir(&pbr_dir)
            .map(|rd| rd.flatten().count())
            .unwrap_or(0);
        assert_eq!(count, 5);
    }
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_dir_all(&write_root);
}

#[test]
fn mcp_tools_list_exposes_all_thirteen_tools() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let read_root = std::env::temp_dir();
    let write_root = temp_path("shader_mcp_tools_list", "");
    let _ = std::fs::create_dir_all(&write_root);
    let db = temp_path("shader_mcp_tools_list_db", ".db");
    let child = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--mcp",
            "--automation-read-root",
            &read_root.display().to_string(),
            "--automation-write-root",
            &write_root.display().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    assert!(child.is_ok());
    if let Ok(mut kid) = child {
        let reqs = concat!(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n"
        );
        if let Some(stdin) = kid.stdin.as_mut() {
            let _ = stdin.write_all(reqs.as_bytes());
            let _ = stdin.flush();
        }
        if let Some(stdout) = kid.stdout.take() {
            let mut reader = BufReader::new(stdout);
            let mut line1 = String::new();
            let mut line2 = String::new();
            assert!(reader.read_line(&mut line1).is_ok());
            assert!(reader.read_line(&mut line2).is_ok());
            let parsed: Result<serde_json::Value, _> = serde_json::from_str(&line2);
            assert!(parsed.is_ok());
            if let Ok(v) = parsed {
                let tools = v
                    .get("result")
                    .and_then(|r| r.get("tools"))
                    .and_then(|t| t.as_array())
                    .map_or(0, Vec::len);
                assert_eq!(tools, 13);
            }
        }
        let _ = kid.kill();
        let _ = kid.wait();
    }
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_dir_all(&write_root);
}

#[test]
fn mcp_tools_call_shader_status_succeeds() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let read_root = std::env::temp_dir();
    let write_root = temp_path("shader_mcp_call_status", "");
    let _ = std::fs::create_dir_all(&write_root);
    let db = temp_path("shader_mcp_call_status_db", ".db");
    let child = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--mcp",
            "--automation-read-root",
            &read_root.display().to_string(),
            "--automation-write-root",
            &write_root.display().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    assert!(child.is_ok());
    if let Ok(mut kid) = child {
        let req = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{\"name\":\"shader_status\",\"arguments\":{}}}\n";
        if let Some(stdin) = kid.stdin.as_mut() {
            let _ = stdin.write_all(req.as_bytes());
            let _ = stdin.flush();
        }
        if let Some(stdout) = kid.stdout.take() {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            assert!(reader.read_line(&mut line).is_ok());
            assert!(line.contains("shadercraft"));
            assert!(!line.contains("\"isError\":true"));
        }
        let _ = kid.kill();
        let _ = kid.wait();
    }
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_dir_all(&write_root);
}

#[test]
fn mcp_tools_call_render_png_rejects_path_outside_write_root() {
    let exe = env!("CARGO_BIN_EXE_shadercraft-mcp");
    let read_root = std::env::temp_dir();
    let write_root = temp_path("shader_mcp_sandbox_in", "");
    let outside_dir = temp_path("shader_mcp_sandbox_out", "");
    let _ = std::fs::create_dir_all(&write_root);
    let _ = std::fs::create_dir_all(&outside_dir);
    let db = temp_path("shader_mcp_sandbox_db", ".db");
    let escaped_out = outside_dir.join("escape.png");
    let child = Command::new(exe)
        .args([
            "--db",
            &db.display().to_string(),
            "--mcp",
            "--automation-read-root",
            &read_root.display().to_string(),
            "--automation-write-root",
            &write_root.display().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    assert!(child.is_ok());
    if let Ok(mut kid) = child {
        let req = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": {
                "name": "render_png",
                "arguments": {
                    "map": "albedo",
                    "size": 64,
                    "out": escaped_out.display().to_string()
                }
            }
        });
        let line_out = format!("{req}\n");
        if let Some(stdin) = kid.stdin.as_mut() {
            let _ = stdin.write_all(line_out.as_bytes());
            let _ = stdin.flush();
        }
        if let Some(stdout) = kid.stdout.take() {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            assert!(reader.read_line(&mut line).is_ok());
            assert!(line.contains("isError") || line.contains("refusing"));
            assert!(!escaped_out.exists());
        }
        let _ = kid.kill();
        let _ = kid.wait();
    }
    let _ = std::fs::remove_file(&db);
    let _ = std::fs::remove_dir_all(&write_root);
    let _ = std::fs::remove_dir_all(&outside_dir);
}
