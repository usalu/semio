//! 🧪️ Native MCP fixture runner for status output and its public argument boundary.

use semio_framework_repo_mcp as mcp;
use std::{io::BufRead, sync::Arc};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("capacity") if std::env::var_os("SEMIO_PRESSURE_HISTORY_MCP_FIXTURE").is_some() => {
            let fixture = std::env::var_os("SEMIO_PRESSURE_HISTORY_MCP_FIXTURE").unwrap();
            let fixture: serde_json::Value = serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
            if args == ["capacity", "status", "--json"] {
                println!("{}", fixture["ordinary"]);
            } else if args == ["capacity", "status", "--pressure-history"] {
                match std::env::var("SEMIO_PRESSURE_HISTORY_FIXTURE_MODE").as_deref() {
                    Ok("native-unavailable") => {
                        println!("{}", fixture["unavailable"]);
                        std::process::exit(2);
                    }
                    Ok("wrong-operation") => println!("{}", fixture["ordinary"]),
                    Ok("partial") => print!("{{\"version\":1"),
                    Ok("extra-field") => {
                        let mut history = fixture["history"].clone();
                        history["command"] = serde_json::json!("unscoped");
                        println!("{history}");
                    }
                    _ => println!("{}", fixture["history"]),
                }
            } else {
                std::process::exit(3);
            }
            return;
        }
        Some("session") => {
            println!("{}", r#"{"session":{"agent":{"id":"fixture-agent"},"id":"fixture-session"},"address":"fixture-address"}"#);
            return;
        }
        Some("cache") if std::env::var_os("SEMIO_RECEIPT_FIXTURE").is_some() => {
            use std::io::Write;
            assert_eq!(args[1], "status");
            assert!(args.iter().any(|arg| arg == "--json"));
            let report = std::env::var("SEMIO_RECEIPT_FIXTURE").unwrap();
            match std::env::var("SEMIO_RECEIPT_MODE").as_deref() {
                Ok("failure") => {
                    eprintln!("fixture refused");
                    std::process::exit(7);
                }
                Ok(mode @ ("padded" | "truncated")) => {
                    let mut out = std::io::stdout().lock();
                    for _ in 0..if mode == "padded" { 5 } else { 129 } {
                        out.write_all(&[b' '; 65536]).unwrap();
                    }
                    writeln!(out,"{report}").unwrap();
                }
                _ => println!("{report}"),
            }
            return;
        }
        Some("remote-cache") => {
            if args == ["remote-cache", "status", "--json"] {
                if let Some(trace) = std::env::var_os("SEMIO_REMOTE_STATUS_TRACE") {
                    use std::io::Write;
                    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(trace).unwrap();
                    writeln!(file, "{}",std::env::var("SEMIO_LANGUAGE").unwrap_or_default()).unwrap();
                }
                let fixture: serde_json::Value = serde_json::from_str(include_str!(env!("SEMIO_REMOTE_STATUS_FIXTURE"))).unwrap();
                if let Ok(mode) = std::env::var("SEMIO_REMOTE_STATUS_MODE") {
                    use std::io::Write;
                    let cases: serde_json::Value = serde_json::from_str(include_str!(env!("SEMIO_REMOTE_STATUS_RESULT_FIXTURE"))).unwrap();
                    let mut configured = cases["configured"].clone();
                    match mode.as_str() {
                        "base" => println!("{}", fixture["report"]),
                        "configured" => println!("{configured}"),
                        "padded" => {
                            let mut out = std::io::stdout().lock();
                            for _ in 0..5 { out.write_all(&[b' '; 65536]).unwrap(); }
                            writeln!(out,"{configured}").unwrap();
                        }
                        "malformed" => print!("{{\"version\":"),
                        "scalar" => println!("1"),
                        "wrong" => println!("{{\"foreign\":\"untrusted payload\"}}"),
                        "duplicate" => println!("{{\"version\":0,{}", &fixture["report"].to_string()[1..]),
                        "reserved" => {
                            configured["contract"]["instance"] = serde_json::json!("cas");
                            println!("{configured}");
                        }
                        "rendering" => {
                            configured["renderings"]["?:foreign"] = configured["renderings"]["semio"].clone();
                            println!("{configured}");
                        }
                        "oversized" => {
                            configured["renderings"]["semio"]["applied"] = serde_json::json!(["x".repeat(262_144)]);
                            println!("{configured}");
                        }
                        "truncated" => {
                            let mut out = std::io::stdout().lock();
                            for _ in 0..129 { out.write_all(&[b' '; 65536]).unwrap(); }
                            writeln!(out,"{configured}").unwrap();
                        }
                        "failure" => {
                            eprintln!("fixture refused");
                            std::process::exit(7);
                        }
                        _ => panic!("unexpected local fixture mode"),
                    }
                    return;
                }
                println!("{}", fixture["report"]);
            } else {
                println!("remote cache is not configured");
            }
            return;
        }
        _ => {}
    }
    let tool = mcp::BuildSurface::embedded().unwrap().tools.into_iter()
        .find(|tool| tool.schema.name == "remote_cache_status").unwrap();
    assert!(tool.native);
    let mut server = mcp::repository_server(mcp::RecordingRepository::new(), mcp::Profile::Generic, mcp::Limits::default()).unwrap();
    mcp::register_build_tools(&mut server, std::env::current_exe().unwrap(), std::env::current_dir().unwrap()).unwrap();
    let server = Arc::new(server);
    let session = server.connect("remote-status-proof", None).unwrap();
    for line in std::io::stdin().lock().lines() {
        if let Some(response) = session.dispatch(line.unwrap().as_bytes()).unwrap() {
            println!("{response}");
        }
    }
    if let Some(path) = std::env::var_os("SEMIO_MCP_EVENT_PROOF") {
        let snapshot = server.events().snapshot();
        assert!(mcp::replay_events(&snapshot, 0, 0).is_ok());
        std::fs::write(path, snapshot).unwrap();
    }
}
