//! 🤖️ The MCP configuration file of each headless agent client, derived from the one root dashboard declaration.
//!
//! @see ../🧪️tests/🦀️.rs
//! @see ../../🧪️tests/🧫️fixtures/🤖️agent-client-configuration/🔣️.json

use serde_json::Value;
use std::path::Path;

/// 🤖️ The clients whose file is derived, in output order.
pub const CLIENTS: [&str; 2] = ["claude-code", "codex"];

const MANIFEST: &str = "\u{1F4CB}\u{FE0F}project.json";
const CODEX_MODES: [&str; 4] = ["auto", "prompt", "writes", "approve"];

/// 🔌️ One MCP stdio server as a client starts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub mode: Option<String>,
}

/// 📄️ One derived client file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientFile {
    pub client: &'static str,
    pub path: &'static str,
    pub text: String,
}

/// 🚨️ A client file that differs from what the declaration derives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub client: &'static str,
    pub path: &'static str,
    pub missing: bool,
}

fn quoted(text: &str) -> String {
    serde_json::to_string(text).expect("string encoding")
}

fn toml_key(name: &str) -> String {
    if !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-') { name.to_owned() } else { quoted(name) }
}

fn fail<T>(tool: &str, message: &str) -> Result<T, String> {
    Err(format!("[agents] tool {tool}: {message}"))
}

fn process(tool: &Value, id: &str, values: &Value) -> Result<(Vec<String>, Vec<(String, String)>), String> {
    let parameters = tool["parameters"].as_array().map(Vec::as_slice).unwrap_or_default();
    let unknown: Vec<&str> = values.as_object().into_iter().flatten().map(|(key, _)| key.as_str()).filter(|key| !parameters.iter().any(|parameter| parameter["id"] == *key)).collect();
    if !unknown.is_empty() {
        return fail(id, &format!("no parameter {}", unknown.join(", ")));
    }
    let mut words: Vec<String> = tool["command"].as_array().into_iter().flatten().map(|word| word.as_str().unwrap_or_default().to_owned()).collect();
    let mut env: Vec<(String, String)> = Vec::new();
    for parameter in parameters {
        let name = parameter["id"].as_str().unwrap_or_default();
        let env_name = parameter["valueEnv"].as_str().filter(|value| !value.is_empty());
        let flag = parameter["valueFlag"].as_str().filter(|value| !value.is_empty());
        let positional = parameter["valuePositional"].as_bool().unwrap_or(false);
        if parameter["kind"] != "text" || !(positional || flag.is_some() || env_name.is_some()) {
            return fail(id, &format!("parameter {name} must be a text parameter that is positional, a flag or an environment variable"));
        }
        let value = values.get(name).or_else(|| parameter.get("default"));
        let Some(value) = value else {
            if parameter["required"].as_bool().unwrap_or(false) {
                return fail(id, &format!("parameter {name} needs a value"));
            }
            continue;
        };
        let Some(value) = value.as_str() else { return fail(id, &format!("parameter {name} default must be text")) };
        if let Some(key) = env_name {
            match env.iter_mut().find(|(existing, _)| existing == key) {
                Some(entry) => entry.1 = value.to_owned(),
                None => env.push((key.to_owned(), value.to_owned())),
            }
        } else if positional {
            words.push(value.to_owned());
        } else if let Some(flag) = flag.filter(|flag| flag.ends_with('=')) {
            words.push(format!("{flag}{value}"));
        } else if let Some(flag) = flag {
            words.push(flag.to_owned());
            words.push(value.to_owned());
        }
    }
    Ok((words, env))
}

/// ☁️ The servers every client starts, in declaration order.
pub fn servers_of(tools: &[Value]) -> Result<[Vec<Server>; 2], String> {
    let mut servers: [Vec<Server>; 2] = [Vec::new(), Vec::new()];
    let mut names: Vec<&str> = Vec::new();
    for tool in tools {
        let Some(mcp) = tool.get("mcp").filter(|value| !value.is_null()) else { continue };
        let id = tool["id"].as_str().unwrap_or_default();
        let server = mcp["server"].as_str().unwrap_or_default();
        if names.contains(&server) {
            return Err(format!("[agents] MCP server {server} is declared twice"));
        }
        names.push(server);
        for (client, options) in mcp["clients"].as_object().into_iter().flatten() {
            let Some(slot) = CLIENTS.iter().position(|known| known == client) else { return fail(id, &format!("unknown client {client}")) };
            let mode = options.get("defaultToolsApprovalMode").and_then(Value::as_str);
            if options.get("defaultToolsApprovalMode").is_some() && (client != "codex" || !mode.is_some_and(|mode| CODEX_MODES.contains(&mode))) {
                return fail(id, "defaultToolsApprovalMode requires an allowed Codex mode");
            }
            let (words, env) = process(tool, id, options.get("parameters").unwrap_or(&Value::Null))?;
            let Some((command, args)) = words.split_first().filter(|(command, _)| !command.is_empty()) else { return fail(id, "empty command") };
            servers[slot].push(Server { name: server.to_owned(), command: command.clone(), args: args.to_vec(), env, mode: mode.map(str::to_owned) });
        }
    }
    Ok(servers)
}

fn json_list(items: &[String], indent: &str) -> String {
    if items.is_empty() { return "[]".to_owned(); }
    format!("[\n{}\n{indent}]", items.iter().map(|item| format!("{indent}  {}", quoted(item))).collect::<Vec<_>>().join(",\n"))
}

fn render_claude(servers: &[Server]) -> String {
    let entries: Vec<String> = servers.iter().map(|server| {
        let mut members = vec![format!("      \"type\": \"stdio\""), format!("      \"command\": {}", quoted(&server.command)), format!("      \"args\": {}", json_list(&server.args, "      "))];
        if !server.env.is_empty() {
            let env: Vec<String> = server.env.iter().map(|(key, value)| format!("        {}: {}", quoted(key), quoted(value))).collect();
            members.push(format!("      \"env\": {{\n{}\n      }}", env.join(",\n")));
        }
        format!("    {}: {{\n{}\n    }}", quoted(&server.name), members.join(",\n"))
    }).collect();
    if entries.is_empty() { return "{\n  \"mcpServers\": {}\n}\n".to_owned(); }
    format!("{{\n  \"mcpServers\": {{\n{}\n  }}\n}}\n", entries.join(",\n"))
}

fn render_codex(servers: &[Server]) -> String {
    servers.iter().map(|server| {
        let mode = server.mode.as_ref().map(|mode| format!("default_tools_approval_mode = {}\n", quoted(mode))).unwrap_or_default();
        let env = if server.env.is_empty() { String::new() } else {
            format!("env = {{ {} }}\n", server.env.iter().map(|(key, value)| format!("{} = {}", toml_key(key), quoted(value))).collect::<Vec<_>>().join(", "))
        };
        let args = server.args.iter().map(|arg| quoted(arg)).collect::<Vec<_>>().join(", ");
        format!("[mcp_servers.{}]\n{mode}command = {}\nargs = [{args}]\n{env}enabled = true\n", toml_key(&server.name), quoted(&server.command))
    }).collect::<Vec<_>>().join("\n")
}

/// 🧬️ The client files derived from `tools`, one per client in [`CLIENTS`] order.
pub fn derive(tools: &[Value]) -> Result<Vec<ClientFile>, String> {
    let servers = servers_of(tools)?;
    Ok(vec![
        ClientFile { client: CLIENTS[0], path: ".mcp.json", text: render_claude(&servers[0]) },
        ClientFile { client: CLIENTS[1], path: ".codex/config.toml", text: render_codex(&servers[1]) },
    ])
}

/// 📖️ The dashboard tools declared in the root manifest of `root`.
pub fn read_declared_tools(root: &Path) -> Result<Vec<Value>, String> {
    let path = root.join(MANIFEST);
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let manifest: Value = serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(manifest["metadata"]["semio"]["dashboard"]["tools"].as_array().cloned().unwrap_or_default())
}

fn current(path: &Path, expected: &str) -> bool {
    std::fs::read(path).is_ok_and(|bytes| String::from_utf8_lossy(&bytes).replace("\r\n", "\n") == expected)
}

/// 🔎️ The client files of `root` that differ from the root declaration; line-ending style is not drift.
pub fn check(root: &Path) -> Result<Vec<Drift>, String> {
    let mut drift = Vec::new();
    for file in derive(&read_declared_tools(root)?)? {
        let path = root.join(file.path);
        if !path.exists() {
            drift.push(Drift { client: file.client, path: file.path, missing: true });
        } else if !current(&path, &file.text) {
            drift.push(Drift { client: file.client, path: file.path, missing: false });
        }
    }
    Ok(drift)
}

/// ✍️ Writes every client file that differs from the root declaration and returns the paths it changed.
pub fn write(root: &Path) -> Result<Vec<&'static str>, String> {
    let mut changed = Vec::new();
    for file in derive(&read_declared_tools(root)?)? {
        let path = root.join(file.path);
        if path.exists() && current(&path, &file.text) { continue; }
        if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?; }
        std::fs::write(&path, &file.text).map_err(|error| format!("{}: {error}", path.display()))?;
        changed.push(file.path);
    }
    Ok(changed)
}

/// 🚀️ The declared command of one server with its words up to the first flag, for credential flows that complete the command line.
pub fn launcher(tools: &[Value], server: &str) -> Result<(String, Vec<String>), String> {
    let declared = servers_of(tools)?.into_iter().flatten().find(|candidate| candidate.name == server).ok_or_else(|| format!("[agents] no MCP server {server} is declared"))?;
    let end = declared.args.iter().position(|word| word.starts_with("--")).unwrap_or(declared.args.len());
    Ok((declared.command, declared.args[..end].to_vec()))
}

/// 🗣️ A catalog text in one language with `{key}` placeholders substituted.
pub fn text(key: &str, language: &str, values: &[(&str, &str)]) -> String {
    static TEXTS: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("📖️texts/🔣️.json")).expect("agent texts"));
    let mut text = TEXTS[key][language].as_str().or_else(|| TEXTS[key]["en"].as_str()).unwrap_or(key).to_owned();
    for (name, value) in values { text = text.replace(&format!("{{{name}}}"), value); }
    text
}
