//! 🧪️ The Rust derivation equals the fixture rendered by the TypeScript implementation (oracle) and the checked-in client files.

use semio_framework_repo_agent_clients as agents;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🤖️agent-client-configuration/🔣️.json")).expect("fixture")
}

fn tools(fixture: &Value) -> Vec<Value> {
    fixture["declaration"]["tools"].as_array().expect("tools").clone()
}

#[test]
fn renders_exactly_the_oracle_text_for_every_client() {
    let fixture = fixture();
    let files = agents::derive(&tools(&fixture)).unwrap();
    let mut paths: Vec<&str> = files.iter().map(|file| file.path).collect();
    paths.sort_unstable();
    assert_eq!(paths, fixture["files"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>());
    for file in files {
        assert_eq!(file.text, fixture["files"][file.path].as_str().unwrap(), "{}", file.path);
    }
}

#[test]
fn resolves_the_oracle_servers() {
    let fixture = fixture();
    let servers = agents::servers_of(&tools(&fixture)).unwrap();
    for (slot, client) in agents::CLIENTS.iter().enumerate() {
        let expected = fixture["servers"][client].as_array().unwrap();
        assert_eq!(servers[slot].len(), expected.len(), "{client}");
        for (server, row) in servers[slot].iter().zip(expected) {
            assert_eq!(row["name"], server.name.as_str());
            assert_eq!(row["command"], server.command.as_str());
            assert_eq!(row["args"], serde_json::json!(server.args));
            let env: serde_json::Map<String, Value> = server.env.iter().map(|(key, value)| (key.clone(), Value::from(value.as_str()))).collect();
            assert_eq!(row.get("env").cloned().unwrap_or(Value::Null), if env.is_empty() { Value::Null } else { Value::Object(env) });
            assert_eq!(row.get("defaultToolsApprovalMode").and_then(Value::as_str), server.mode.as_deref());
        }
    }
}

#[test]
fn refuses_what_the_oracle_refuses() {
    let fixture = fixture();
    for row in fixture["refusals"].as_array().unwrap() {
        let error = agents::servers_of(&[row["tool"].clone()]).unwrap_err();
        assert!(error.contains(row["message"].as_str().unwrap()), "{}: {error}", row["id"]);
    }
    let tool = tools(&fixture)[0].clone();
    assert!(agents::servers_of(&[tool.clone(), tool]).unwrap_err().contains("declared twice"));
}

#[test]
fn launcher_is_the_declared_words_up_to_the_first_flag() {
    let fixture = fixture();
    for row in fixture["launchers"].as_array().unwrap() {
        let (command, args) = agents::launcher(&tools(&fixture), row["server"].as_str().unwrap()).unwrap();
        assert_eq!(row["expected"], serde_json::json!({"command": command, "args": args}));
    }
}

#[test]
fn the_checked_in_client_files_match_the_declaration() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(8).unwrap();
    assert_eq!(agents::check(root).unwrap(), vec![]);
}

#[test]
fn write_repairs_missing_and_drifted_files_in_a_scratch_copy() {
    let root = std::env::temp_dir().join(format!("agents-fixture-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let fixture = fixture();
    let manifest = serde_json::json!({"metadata": {"semio": {"dashboard": {"tools": tools(&fixture)}}}});
    std::fs::write(root.join("\u{1F4CB}\u{FE0F}project.json"), manifest.to_string()).unwrap();
    assert!(agents::check(&root).unwrap().iter().all(|drift| drift.missing));
    assert_eq!(agents::write(&root).unwrap(), vec![".mcp.json", ".codex/config.toml"]);
    assert!(agents::write(&root).unwrap().is_empty());
    std::fs::write(root.join(".mcp.json"), "{}").unwrap();
    assert_eq!(agents::check(&root).unwrap().len(), 1);
    std::fs::remove_dir_all(&root).unwrap();
}
