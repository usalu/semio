//! 🧪️ Isolated stdio protocol probe for the exact MCP schema, runner and argument planner.

use semio_framework_repo_mcp as mcp;
use std::io::BufRead;
use std::sync::Arc;

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("session") => {
            println!("{}", r#"{"session":{"agent":{"id":"fixture-agent"},"id":"fixture-session"},"address":"fixture-address"}"#);
            return;
        }
        Some("run") => {
            assert_eq!(arguments.len(), 3);
            assert_eq!(arguments[2], "--dry-run");
            if arguments[1] == "fixture:failure" {
                println!("{}", r#"{"diagnostic":"planned fixture failure"}"#);
                std::process::exit(1);
            }
            if arguments[1] == "fixture:malformed" {
                println!("{}", r#"{"tasks":{"roots":[],"tasks":{}}}"#);
                return;
            }
            assert_eq!(arguments[1], "fixture:build");
            println!("{}", r#"{"tasks":{"roots":["fixture:build"],"tasks":{"fixture:build":{"id":"fixture:build","target":{"project":"fixture","target":"build"}}},"dependencies":{"fixture:build":[]}}}"#);
            return;
        }
        _ => {}
    }
    let mut server = mcp::repository_server(mcp::RecordingRepository::new(), mcp::Profile::Generic, mcp::Limits::default()).unwrap();
    mcp::register_build_tools(&mut server, std::env::current_exe().unwrap(), std::env::current_dir().unwrap()).unwrap();
    let session = Arc::new(server).connect("plan-smoke", None).unwrap();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        if let Some(response) = session.dispatch(line.as_bytes()).unwrap() {
            println!("{response}");
        }
    }
}
