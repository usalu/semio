from pathlib import Path
import json, re, subprocess

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor")
ticket = Path(__file__).parent
commands = (base / "🎮️commands/🦀️.rs").read_text()
interaction = (base / "🕹️interaction/🦀️.rs").read_text()
rows = json.loads((base / "🎮️commands/🧪️tests/scope.json").read_text())

def function(source, name):
    start = source.index("pub fn " + name + "(")
    first = source.index("{", start)
    depth = 1
    index = first + 1
    while depth:
        depth += (source[index] == "{") - (source[index] == "}")
        index += 1
    return source[start:index]

def literal(value):
    return json.dumps(value, ensure_ascii=False)

def option(value):
    return "None" if value is None else "Some(" + literal(value) + ".into())"

tools = re.search(r"pub const TOOLS: &\[&str\] = &\[.*?\];", interaction, re.S).group()
utilities = re.search(r"pub const UTILITY_IDS: &\[&str\] = &\[.*?\];", commands, re.S).group()
code = ["use std::collections::BTreeMap;", "mod semio_plugin { use super::*; #[derive(Default)] pub struct ViewModel { pub window_id: Option<String>, pub focused_window_id: Option<String>, pub active_utility_id: Option<String>, pub active_tool_id: Option<String>, pub active_utility_by_window_id: BTreeMap<String, Option<String>>, pub window_instances: Vec<ViewWindowInstance> } pub struct ViewWindowInstance { pub id:String, pub window_kind_id:String } }", "const WINDOW_KIND_ID: &str = \"dwg-canvas\";", "mod interaction {"+tools+"}", utilities, function(commands,"is_app_tool"), function(commands,"canvas_window"), function(commands,"active_gesture"), "#[test] fn portable_scope_cases() {"]
for row in rows:
    code.append("let mut view=semio_plugin::ViewModel::default();")
    for id, kind in [("left","dwg-canvas"),("right","dwg-canvas"),("side","dwg-layers")]:
        code.append("view.window_instances.push(semio_plugin::ViewWindowInstance{id:"+literal(id)+".into(),window_kind_id:"+literal(kind)+".into()});")
    for key, field in [("window","window_id"),("focused","focused_window_id"),("projected","active_utility_id"),("tool","active_tool_id")]:
        code.append("view."+field+"="+option(row[key])+";")
    for id, value in row["selection"].items():
        code.append("view.active_utility_by_window_id.insert("+literal(id)+".into(),"+option(value)+");")
    code.append("assert_eq!(canvas_window(&view),"+("None" if row["canvas"] is None else "Some("+literal(row["canvas"])+")")+");")
    code.append("assert_eq!(active_gesture(&view),"+option(row["utility"])+");")
code.append("}")
catalog = json.loads((base / "🎮️commands/🧪️tests/catalog.json").read_text())
code.append("#[test] fn portable_catalog_cases() {")
for name, belongs in [("utilities", False), ("tools", True)]:
    for id in catalog[name]:
        code.append("assert_eq!(is_app_tool("+literal(id)+"),"+str(belongs).lower()+");")
code.append("assert_eq!(interaction::TOOLS.len(),"+str(sum(len(values) for values in catalog.values()))+");")
code.append("}")
out = ticket / "🗑️generated/dwg-isolated"
source = ticket / "🗑️generated/dwg-isolated.rs"
source.write_text("\n".join(code))
subprocess.run(["rustc", "--edition=2021", "--test", str(source), "-o", str(out)], check=True)
subprocess.run([str(out.resolve())], check=True)
