//! 🤖️ The derived MCP tools against the commands they run: the same content, and reading commands that write nothing.

use semio_framework_repo_cli_command_framework::CommandControl;
use semio_framework_repo_cli_mcp_verb::RepoRepository;
use semio_framework_repo_commands::{derived_tools, DerivedTool, Effect};
use semio_framework_repo_mcp::{repository_server, serve, Limits, Profile};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Wire(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Wire {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("wire").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn scratch(name: &str) -> PathBuf {
    let root = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("owned test artifacts required")).join(name);
    std::fs::create_dir_all(root.join("folder")).expect("scratch root");
    std::fs::write(root.join("folder/note.md"), "# Title\n\ntext\n").expect("scratch file");
    root
}

fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).expect("readable scratch") {
            let path = entry.expect("entry").path();
            if path.file_name().is_some_and(|name| name == ".cache") {
                continue;
            }
            if path.is_dir() {
                out.insert(path.clone(), Vec::new());
                pending.push(path);
            } else {
                out.insert(path.clone(), std::fs::read(&path).unwrap_or_default());
            }
        }
    }
    out
}

fn call(root: &Path, name: &str, arguments: &Value) -> Value {
    let repository = RepoRepository::open(root, Profile::Generic).with_runner(super::run_captured);
    let server = Arc::new(repository_server(repository, Profile::Generic, Limits::default()).expect("server"));
    let requests = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"derived-tools","version":"1"}}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized","params":{}}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":arguments}}),
    ];
    let output = Wire::default();
    serve(&server, "derived-tools", (requests.map(|request| request.to_string()).join("\n") + "\n").as_bytes(), output.clone()).expect("serve");
    let wire = String::from_utf8(output.0.lock().expect("wire").clone()).expect("UTF-8 wire");
    wire.lines().map(|line| serde_json::from_str::<Value>(line).expect("JSON")).find(|reply| reply["id"] == 2).expect("tool reply")["result"].clone()
}

fn command_line(root: &Path, argv: &[String]) -> (i32, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = super::run_captured(argv, root, CommandControl { cancelled: Arc::new(|| false), language: "en" }, &mut out, &mut err);
    (exit, String::from_utf8_lossy(&out).into_owned())
}

fn smallest_call(tool: &DerivedTool) -> Value {
    Value::Object(tool.inputs.iter().filter(|input| input.required).map(|input| {
        let text = input.values.first().cloned().unwrap_or_else(|| "folder/note.md".to_owned());
        (input.name.clone(), match input.kind { "boolean" => json!(true), "integer" => json!(1), "array" => json!([text]), _ => json!(text) })
    }).collect::<Map<_, _>>())
}

#[test]
fn a_derived_tool_and_its_command_give_the_same_content() {
    let root = scratch("derived-tools-parity");
    let cases: Vec<Value> = serde_json::from_str(include_str!("../../../📇️commands/🧫️fixtures/🔣️parity.json")).expect("parity cases");
    for case in cases {
        let name = case["tool"].as_str().expect("tool");
        let tool = derived_tools().into_iter().find(|tool| tool.name == name).unwrap_or_else(|| panic!("no tool {name}"));
        let argv = tool.argv(&case["arguments"]).expect("argv");
        let (exit, output) = command_line(&root, &argv);
        let reply = call(&root, name, &case["arguments"]);
        assert_eq!(reply["structuredContent"]["exit"], exit, "{name}: {reply}");
        assert_eq!(reply["isError"].as_bool().unwrap_or(false), exit != 0, "{name}: {reply}");
        if !output.is_empty() {
            assert_eq!(reply["content"][0]["text"], output.as_str(), "{name}");
        }
    }
}

#[test]
fn a_tool_declared_as_reading_writes_nothing() {
    let root = scratch("derived-tools-effects");
    let before = files(&root);
    for tool in derived_tools().into_iter().filter(|tool| tool.effects == [Effect::Reads]) {
        let argv = tool.argv(&smallest_call(&tool)).unwrap_or_else(|error| panic!("{}: {error}", tool.name));
        command_line(&root, &argv);
        assert_eq!(files(&root), before, "{} is declared as reading and changed the tree: {argv:?}", tool.name);
    }
}
