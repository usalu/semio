"""🧮️ Compare Rust draft switching with a SQLite keyed store and the React fixture."""
import json
from pathlib import Path
import subprocess

elements = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
fixture = elements / "🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/owners.json"
source = elements / "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎹️commands/🧬️component/🦀️.rs"
api = source.read_text().split("use super::*;", 1)[1].split("/// 🎹️ `CommandState`", 1)[0]
rows = json.loads(fixture.read_text())["next"]
import sqlite3

prefix = """
use std::collections::HashMap;
use serde_json::Value;
mod serde_json {
    pub type Map<K, V> = std::collections::BTreeMap<K, V>;
    pub type Value = i64;
}
mod semio_renderer_wgpu_shell_prefs {
    pub struct App { pub id: String }
    pub struct ActiveSession { pub app: App, pub plugin_id: String, pub instance_id: u32 }
}
fn owner(slot: u32) -> CommandDraftOwner {
    CommandDraftOwner { plugin_id: "draw".into(), app_id: "edit".into(), instance_id: slot }
}
"""
ids = {"one": 2, "other": 3}
steps = []
with sqlite3.connect(":memory:") as sql:
    sql.execute("CREATE TABLE drafts (owner TEXT PRIMARY KEY, width INTEGER NOT NULL)")
    for row in rows:
        retired = row.get("retire")
        if retired:
            sql.execute("DELETE FROM drafts WHERE owner = ?", (retired,))
        active = row["active"]
        if "typed" in row:
            sql.execute("INSERT OR REPLACE INTO drafts VALUES (?, ?)", (active, row["typed"]))
        entry = sql.execute("SELECT width FROM drafts WHERE owner = ?", (active,)).fetchone()
        expected = entry[0] if entry else None
        assert expected == row.get("typed", row.get("expected")), row
        live = ", ".join(f"owner({slot})" for name, slot in ids.items() if name != retired)
        steps.append(f"store.reconcile(Some(owner({ids[active]})), &[{live}], &mut expanded, &mut arguments);")
        if steps:
            steps.append("if let Some(token) = old.as_deref() { assert!(!store.admits(key, Some(token))); }")
        steps.append("old = Some(store.generation()); assert!(store.admits(key, old.as_deref()));")
        if "typed" in row:
            steps.append(f'expanded = Some(key.into()); arguments.entry(key.into()).or_default().insert("width".into(), {row["typed"]});')
        value = "None" if expected is None else f"Some({expected})"
        steps.append(f'assert_eq!(arguments.get(key).and_then(|map| map.get("width")).copied(), {value});')
        steps.append('assert_eq!(arguments["os:preferences"]["scale"], 2);')

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "command-drafts.rs"
harness.write_text(prefix + api + """
fn main() {
    let mut store = ParkedCommandDrafts::default();
    let mut expanded = None;
    let mut arguments = HashMap::from([("os:preferences".into(), serde_json::Map::from_iter([("scale".into(), 2)]))]);
    let key = "app:draw:edit:resize";
    let mut old: Option<String> = None;
""" + "\n".join(steps) + "\n}")
executable = generated / "command-drafts-check"
subprocess.run(["rustc", "--edition=2024", "-o", str(executable), str(harness)], check=True)
subprocess.run([str(executable)], check=True)
print(f"{len(rows)} command draft transitions matched SQLite and revoked stale controls")
