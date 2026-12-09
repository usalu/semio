//! 🪧️ Owner markers: the role and id a package manifest declares for itself, the skipped build-output names and the emoji-free ids.
//! @see 🪧️owner-markers/🟦️.ts

use crate::taxonomy::Taxonomy;
use serde_json::Value;

const DISCOVERY_SKIP_DIRS: [&str; 15] = ["node_modules", "target", "dist", "📤️dist", ".git", ".🧬semio", "🤖️generated", "🗑️generated", "🔌️plugin-modules", "pkg", "storybook-static", "temp", ".venv", "coverage", "__pycache__"];

/// ⏭️ True for build output and tool directories discovery never enters (`target` and `target-<slug>` included).
pub fn is_discovery_skip_directory(name: &str) -> bool {
    DISCOVERY_SKIP_DIRS.contains(&name) || matches!(name, "client" | "client_bin") || name.strip_prefix("target").is_some_and(|rest| rest.is_empty() || rest.strip_prefix('-').is_some_and(|slug| slug.split('-').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))))
}

/// 🔤️ Drops every non-ASCII code point (emoji and variation selectors): `"✒️writer"` becomes `"writer"`.
pub fn strip_emoji(segment: &str) -> String { segment.chars().filter(char::is_ascii).collect() }

/// 🔍️ The body of a dotted TOML table, up to the next `[…]` header.
pub fn toml_table_body(text: &str, table: &str) -> Option<String> {
    let header = format!("[{table}]");
    let lines: Vec<&str> = text.split('\n').collect();
    let start = lines.iter().position(|line| line.trim() == header)?;
    Some(lines[start + 1..].iter().take_while(|line| !line.trim().starts_with('[')).copied().collect::<Vec<_>>().join("\n"))
}

/// 🔑️ The first line `key = "value"` (key at line start, non-empty value without quotes) of a TOML body.
pub fn line_value(body: &str, key: &str) -> Option<String> {
    body.split('\n').find_map(|line| {
        let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim_start().strip_prefix('"')?;
        let value = &rest[..rest.find('"')?];
        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// 🏓️ Walks a dotted key path into a parsed JSON object.
pub fn json_table<'a>(value: &'a Value, table: &str) -> Option<&'a Value> {
    let found = table.split('.').try_fold(value, |current, key| current.is_object().then(|| &current[key]))?;
    found.is_object().then_some(found)
}

/// 🏷️ A declared role and optional id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marker {
    pub role: String,
    pub id: Option<String>,
}

/// 📖️ Resolves the semio marker of manifest text for one ecosystem; `None` when the ecosystem is opaque or declares no role.
pub fn parse_semio_marker(content: &str, lang: &str, taxonomy: &Taxonomy) -> Option<Marker> {
    let spec = taxonomy.get("ecosystems").get(lang)?.get("marker").filter(|marker| marker.is_object())?;
    let (table, role_key, id_key) = (spec["table"].as_str()?, spec["roleKey"].as_str()?, spec["idKey"].as_str()?);
    let (role, id) = if spec["format"] == "toml" {
        let body = toml_table_body(content, table).filter(|body| !body.is_empty())?;
        (line_value(&body, role_key), line_value(&body, id_key))
    } else {
        let parsed: Value = serde_json::from_str(content).ok()?;
        let table = json_table(&parsed, table)?;
        (table[role_key].as_str().map(str::to_owned), table[id_key].as_str().map(str::to_owned))
    };
    Some(Marker { role: role?, id: id.filter(|id| !id.is_empty()) })
}

/// 🆔️ The manifest's own package name, else the emoji-stripped dash-joined owner path.
pub fn fallback_package_id(content: &str, lang: &str, owner_rel: &str) -> String {
    let named = if lang == "🦀️rust" { line_value(content, "name") } else { serde_json::from_str::<Value>(content).ok().and_then(|value| value["name"].as_str().filter(|name| !name.is_empty()).map(str::to_owned)) };
    named.unwrap_or_else(|| owner_rel.replace('\\', "/").split('/').map(strip_emoji).filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-"))
}
