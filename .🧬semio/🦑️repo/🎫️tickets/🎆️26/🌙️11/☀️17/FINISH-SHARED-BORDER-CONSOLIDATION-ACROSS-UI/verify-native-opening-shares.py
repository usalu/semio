"""📐 Verify native layout opening shares with the shared browser fixture and SQLite."""
import json
import re
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
source = Path(sys.argv[1]).read_text(encoding="utf-8")
specification = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
fixtures = specification["openingShares"]


def extract(name, text=source):
    """✂️ Take a complete production layout function."""
    first = text.index(f"fn {name}(")
    return text[first:text.index("\n\n", first)]


rust = """
#[derive(Clone)]
enum Axis { Horizontal, Vertical }
#[derive(Clone, Copy)]
enum WindowStackCorner { TopLeft }
#[derive(Clone)]
enum N {
    Window { window_kind_id: String, title: Option<String>, instance_id: Option<String>, template_id: Option<String>, corner: Option<WindowStackCorner> },
    Stack { size: Option<f64>, active_window_id: Option<String>, children: Vec<N> },
    Split { axis: Axis, size: Option<f64>, children: Vec<N> },
}
"""
for method in ("window_id", "size_of", "with_size", "with_corner", "single_stack", "contains_window_kind", "layout_shares", "open_window_to_right"):
    rust += extract(method) + "\n"
rust += """
fn window(id: &str) -> N {
    N::Window { window_kind_id: id.into(), title: None, instance_id: None, template_id: None, corner: None }
}
fn layout(children: &[(&str, Option<f64>)]) -> N {
    let mut stacks: Vec<N> = children.iter().map(|(id, size)| with_size(single_stack(&window(id)), *size)).collect();
    match stacks.len() {
        0 => N::Stack { size: None, active_window_id: None, children: stacks },
        1 => stacks.remove(0),
        _ => N::Split { axis: Axis::Horizontal, size: None, children: stacks },
    }
}
fn check(current: &[(&str, Option<f64>)], authored: &[(&str, Option<f64>)], open: &str, expected: &[(&str, f64)]) {
    let result = open_window_to_right(layout(current), &window(open), Some(&layout(authored)));
    let panels = match &result { N::Split { children, .. } => children.as_slice(), _ => std::slice::from_ref(&result) };
    let shares: Vec<_> = panels.iter().map(|panel| {
        let N::Stack { children, size, .. } = panel else { panic!("expected a stack") };
        (window_id(&children[0]), (size.unwrap_or(1.0) * 10_000.0).round() / 10_000.0)
    }).collect();
    assert_eq!(shares, expected);
}
"""

flow = Path(sys.argv[3]) if len(sys.argv) > 3 else None
if flow:
    rust += """
struct WindowLayout { root: N }
struct NamedLayout { id: String, layout: WindowLayout }
struct LocalizedLabel;
impl LocalizedLabel { fn native(_: &str, _: &str) -> Self { Self } }
enum ActionKind { Mutation, View }
struct ActionArgDef;
impl ActionArgDef {
    fn text(_: &str, _: LocalizedLabel) -> Self { Self }
    fn any(_: &str, _: LocalizedLabel) -> Self { Self }
    fn index(_: &str, _: LocalizedLabel) -> Self { Self }
    fn required(self) -> Self { self }
    fn hidden(self) -> Self { self }
    fn describe(self, _: LocalizedLabel) -> Self { self }
}
struct CommandDefinition { in_palette: bool }
impl CommandDefinition {
    fn bounded_catalog(_: &str, _: LocalizedLabel, _: &str, _: ActionKind) -> Self { Self { in_palette: true } }
    fn with_args<const N: usize>(self, _: [ActionArgDef; N]) -> Self { self }
}
struct ModeDefinition { id: String, label: LocalizedLabel, icon_id: String, tools: Vec<String>, layout_id: Option<String>, commands: Vec<CommandDefinition> }
fn create_named_layout(id: &str, _: LocalizedLabel, layout: WindowLayout, _: &str, _: Option<String>, _: Option<()>) -> NamedLayout {
    NamedLayout { id: id.into(), layout }
}
fn profile(mode: ModeDefinition, layout: WindowLayout, expected: &[(&str, &str, f64)], layout_name: Option<&str>, mode_name: &str) {
    assert_eq!(mode.id, mode_name);
    assert_eq!(mode.layout_id.as_deref(), layout_name, "{mode_name} layout binding");
    let N::Split { axis: Axis::Horizontal, children, .. } = layout.root else { panic!("expected a horizontal profile") };
    let geometry: Vec<_> = children.iter().map(|pane| {
        let N::Stack { size, children, .. } = pane else { panic!("expected one stack") };
        let [N::Window { window_kind_id, title, .. }] = children.as_slice() else { panic!("expected one window") };
        (window_kind_id.as_str(), title.as_deref().unwrap(), size.unwrap() * 1000.0)
    }).collect();
    assert_eq!(geometry.len(), expected.len());
    for (actual, expected) in geometry.iter().zip(expected) {
        assert_eq!((actual.0, actual.1), (expected.0, expected.1));
        assert!((actual.2 - expected.2).abs() < 0.001);
    }
}
"""
    rust += "\n".join(extract(method) for method in ("empty_stack", "create_window_layout", "create_default_layout")) + "\n"
    vocabulary = (flow / "🧱️editor-vocabulary/🦀️.rs").read_text(encoding="utf-8")
    rust += "\n".join(re.findall(r"^pub const FLOW_PLAY_WINDOW_.*?;$", vocabulary, re.MULTILINE)) + "\n"
    compiled = (flow / "🎭️modes/✏️edit/🪟️windows/🗣️compiled/🦀️.rs").read_text(encoding="utf-8")
    rust += "mod compiled { " + re.search(r"^pub const FLOW_PLAY_WINDOW_COMPILED.*?;$", compiled, re.MULTILINE).group() + " }\n"
    for folder, mode in (("✏️edit", "edit"), ("🧬️generate", "generate")):
        module = (flow / "🎭️modes" / folder / "🦀️.rs").read_text(encoding="utf-8")
        rust += f"mod {mode} {{ use super::*;\n"
        rust += "\n".join(re.findall(r"^pub const FLOW_PLAY_(?:MODE|LAYOUT)_.*?;$", module, re.MULTILINE)) + "\n"
        rust += "\n".join("pub " + extract(method, module) for method in ("definition", "layout")) + "\n}\n"
rust += "fn main() {\n"

with sqlite3.connect(":memory:") as db:
    for row in fixtures:
        projected = db.execute("""
            with existing as (
                select key, value ->> 0 as pane, coalesce(value ->> 1, 1.0 / json_array_length(:current)) as size
                from json_each(:current)
            ), template as (
                select value ->> 0 as pane, coalesce(value ->> 1, 1.0 / json_array_length(:declared)) as size
                from json_each(:declared) where json_array_length(:declared) > 1
            ), incoming(share) as (
                select case when not exists (select 1 from existing) then 1.0
                    else coalesce((select min(0.5, max(0.1, coalesce(size / nullif((select sum(size) from template), 0), 1.0 / (select count(*) from template)))) from template where pane = :window),
                                  1.0 / ((select count(*) from existing) + 1)) end
            )
            select pane, round(coalesce(size / nullif((select sum(size) from existing), 0), 1.0 / (select count(*) from existing)) * (1.0 - share), 4) from existing, incoming
            union all select :window, round(share, 4) from incoming
        """, {**row, "current": json.dumps(row["current"]), "declared": json.dumps(row["declared"])}).fetchall()
        assert [list(record) for record in projected] == row["expected"]
        inputs = [
            "&[" + ", ".join(f"({json.dumps(id)}, " + ("None" if size is None else f"Some({float(size)})") + ")" for id, size in row[key]) + "]"
            for key in ("current", "declared")
        ]
        expected = ", ".join(f"({json.dumps(id)}, {float(share)})" for id, share in projected)
        rust += f"check({', '.join(inputs)}, {json.dumps(row['window'])}, &[{expected}]);\n"
    if flow:
        for row in specification["flowProfiles"]:
            panes = db.execute("select value ->> 0, value ->> 1, (value ->> 2) * 1000.0 from json_each(?) order by key", (json.dumps(row["panes"]),)).fetchall()
            assert abs(sum(pane[2] for pane in panes) - 1000.0) < 0.001
            expected = ", ".join(f"({json.dumps(id)}, {json.dumps(title)}, {width})" for id, title, width in panes)
            mode = row["mode"]
            if row["layout"] is None:
                rust += f'profile({mode}::definition(), {mode}::layout(), &[{expected}], None, "{mode}");\n'
            else:
                rust += f'let named = {mode}::layout(); assert_eq!(named.id, {json.dumps(row["layout"])});\n'
                rust += f'profile({mode}::definition(), named.layout, &[{expected}], Some(&named.id), "{mode}");\n'

output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
fixture = output / "native-opening-shares.rs"
program = output / "native-opening-shares"
fixture.write_text(rust + "}\n", encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", "-Adead_code", "-o", str(program), str(fixture)], check=True)
subprocess.run([str(program)], check=True)
print(f"Rust and SQLite agreed on {len(fixtures)} shared layout opening cases")
if flow:
    print("Both authored Flow layouts matched their shared profiles")
