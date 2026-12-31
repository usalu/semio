"""🎯 Check the production WGPU Find retention predicate against a SQLite ownership model."""
import json
import subprocess
import sys
import sqlite3
from pathlib import Path


def main():
    fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    native = Path(sys.argv[2]).read_text(encoding="utf-8")
    output = Path(sys.argv[3])
    start = native.index("            let current = window == Some(pending.window_id.as_str())")
    check = native[start:native.index("            let input_id =", start)]
    code = """
struct Mounts(String);
impl Mounts {
    fn accepts(&self, _: &str, mount: Option<&str>) -> bool { mount == Some(self.0.as_str()) }
}
struct Windows { window_control_mounts: Mounts }
struct Documents { app_document_identities: Identities }
struct Identities(u64);
impl Identities {
    fn generation(&self, _: &(String, u32)) -> Option<u64> { Some(self.0) }
}
struct Context { windows: Windows, docs: Documents }
struct Pending {
    window_id: String, window_mount: String, plugin_id: String, app_id: String,
    instance_id: u32, tool_id: String, document_generation: Option<u64>, deadline: f64,
}
struct ViewState { active_tool_id: Option<String> }
struct Session { plugin_id: String, app: App, instance_id: u32, view_state: ViewState }
struct App { id: String }
impl Context {
    fn owns(&self, pending: Pending, window: Option<&str>, session: Option<&Session>, now: f64) -> bool {
        let chrome_now_ms = || now;
        let owner = (pending.plugin_id.clone(), pending.instance_id);
"""
    code += check + "        current\n    }\n}\n"
    code += """
fn verify(change: &str, expected: bool) {
    let owner = Pending {
        window_id: "sheet-one".into(), window_mount: "1".into(), plugin_id: "xlsx".into(),
        app_id: "editor".into(), instance_id: 7, tool_id: "findCells".into(),
        document_generation: Some(5), deadline: 100.0,
    };
    let context = Context {
        windows: Windows { window_control_mounts: Mounts(if change == "mount" { "2" } else { "1" }.into()) },
        docs: Documents { app_document_identities: Identities(if change == "document" { 6 } else { 5 }) },
    };
    let session = Session {
        plugin_id: "xlsx".into(),
        app: App { id: if change == "app" { "other" } else { "editor" }.into() },
        instance_id: if change == "instance" { 8 } else { 7 },
        view_state: ViewState { active_tool_id: Some(if change == "tool" { "pan" } else { "findCells" }.into()) },
    };
    let window = if change == "pane" { "sheet-two" } else { "sheet-one" };
    assert_eq!(context.owns(owner, Some(window), Some(&session), if change == "deadline" { 101.0 } else { 90.0 }), expected, "{change}");
}
fn main() {
"""
    with sqlite3.connect(":memory:") as database:
        for row in fixture["retainedFocus"]:
            mismatches = tuple(int(row["change"] == key) for key in ("pane", "mount", "app", "instance", "tool", "document", "deadline"))
            current, = database.execute("SELECT NOT (? OR ? OR ? OR ? OR ? OR ? OR ?)", mismatches).fetchone()
            assert bool(current) == row["current"], row
            code += f"    verify({json.dumps(row['change'])}, {str(row['current']).lower()});\n"
    code += "}\n"
    path = output / "native-find-focus.rs"
    binary = output / ("native-find-focus.exe" if sys.platform == "win32" else "native-find-focus")
    path.write_text(code, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)
    print(f"SQLite and the WGPU Find retention predicate verified {len(fixture['retainedFocus'])} cases")


if __name__ == "__main__":
    main()
