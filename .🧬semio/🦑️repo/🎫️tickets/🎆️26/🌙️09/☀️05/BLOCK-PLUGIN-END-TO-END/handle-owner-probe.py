from pathlib import Path
import subprocess

root = Path.cwd()
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END"
source = next((root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d").glob("**/📇️routes/🔀️hubs/🦀️.rs")).read_text()
start = source.index("        let owned_ids: std::collections::BTreeSet<_> = catalogs.handles.iter()")
end = source.index("}).map(|row| {", start) + len("})")
selection = source[start:end]
rust = r'''
#[derive(Clone)]
struct Text(String);
impl Text {
    fn eq_str(&self, value: &str) -> bool { self.0 == value }
    fn to_string_owner(&self) -> String { self.0.clone() }
}
struct Row { id: Text, catalog_id: Option<Text>, label: String }
struct Handle { handle_kind: String }
struct Catalogs { handles: Vec<Row> }
struct Block { handles: Vec<Handle> }
fn text(s: &str) -> Text { Text(s.into()) }
fn row(id: &str, owner: Option<&str>, label: &str) -> Row {
    Row { id: text(id), catalog_id: owner.map(text), label: label.into() }
}
fn select(catalogs: &Catalogs, block: &Block, id: &str) -> Vec<(String, String)> {
    SELECTION.map(|row| (row.id.to_string_owner(), row.label.clone())).collect()
}
fn main() {
    let catalogs = Catalogs { handles: vec![
        row("shared", Some("other"), "foreign"),
        row("unused", Some("cell"), "unused"),
        row("shared", None, "ambient duplicate"),
        row("shared", Some("cell"), "cell"),
        row("fallback", None, "fallback"),
        row("foreign-only", Some("other"), "foreign only"),
        row("unused-ambient", None, "unused ambient"),
    ] };
    let block = Block { handles: vec![
        Handle { handle_kind: "shared".into() },
        Handle { handle_kind: "fallback".into() },
        Handle { handle_kind: "foreign-only".into() },
    ] };
    let selected = select(&catalogs, &block, "cell");
    assert_eq!(selected, vec![("unused".into(), "unused".into()), ("shared".into(), "cell".into()), ("fallback".into(), "fallback".into())]);
    let other = select(&catalogs, &block, "other");
    assert_eq!(other, vec![("shared".into(), "foreign".into()), ("fallback".into(), "fallback".into()), ("foreign-only".into(), "foreign only".into())]);
    println!("owner-selection: pass");
}
'''.replace("    SELECTION", selection)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
probe = generated / "handle-owner-probe.rs"
binary = generated / "handle-owner-probe"
probe.write_text(rust)
subprocess.run(["rustc", "--edition=2021", str(probe), "-o", str(binary)], check=True)
result = subprocess.run([str(binary)], text=True, capture_output=True, check=True)
assert result.stdout == "owner-selection: pass\n"
print(result.stdout, end="")
