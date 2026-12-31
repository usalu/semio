"""📄 Verify native pane retirement against a relational page register."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
staging = Path(sys.argv[1])
source = (staging / "⚓️dock/🪟️tree-windows/🦀️.rs").read_text(encoding="utf-8")
controls = (staging / "🚶️session/⌨️keyboard-and-palette/🦀️.rs").read_text(encoding="utf-8")


def extract(start):
    """✂️ Extract an entire production function."""
    first = source.index(start)
    end = "\n" + start[:len(start) - len(start.lstrip())] + "}\n"
    return source[first:source.index(end, first) + len(end)]


rust = """
use std::collections::{BTreeMap, BTreeSet};

mod semio_framework {
    pub const VIEW_CONTEXT_TREE_WINDOWS: usize = 64;
    pub struct TreeWindowRequest { pub body_key: String, pub node_key: String, pub open: Option<bool>, pub offset: u32, pub rows: u32 }
}

#[derive(Default)]
struct Table { rows: Option<Row>, columns: Option<Row> }
struct Row { key: String, offset: u32, rows: u32 }
#[derive(Default)]
struct WindowTables { tables: BTreeMap<String, Table> }

#[derive(Default)]
struct Body {
    form_pages: BTreeMap<String, u32>,
    resource_pages: BTreeMap<String, BTreeMap<String, u32>>,
    table_viewports: BTreeMap<String, WindowTables>,
    open: BTreeMap<String, bool>,
    windows: BTreeMap<String, (u32, u32)>,
    measured: BTreeSet<String>,
}

#[derive(Default)]
struct Scheduler {
    bodies: BTreeMap<String, Body>,
    pending: BTreeSet<String>,
    open_now: bool,
}
"""
rust += extract("pub fn tree_window_sendable_identifier") + "\nimpl Scheduler {\n"
rust += extract("    pub fn set_form_page") + "\n"
rust += extract("    pub fn retain_resource_windows") + "\n"
rust += "fn viewport_rows_or_default(&self) -> u32 { 48 }\n"
rust += extract("    pub fn view_state_fields_for") + "\n"
retirement = "self.dock.tree_windows.retire_window(window_id);"
has_retirement = retirement in controls
if has_retirement:
    rust += extract("    pub fn retire_window(") + "\n"
rust += """
}

fn main() {
    let mut scheduler = Scheduler::default();
"""

cases = json.loads((ticket / "native-form-page-lifetime.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("create table pages(body, window, page, primary key(body, window))")
    for row in cases:
        window = json.dumps(row["window"])
        if row["operation"] == "retire":
            db.execute("delete from pages where window = :window", row)
            if has_retirement:
                rust += f"scheduler.retire_window({window});\n"
            else:
                rust += f"scheduler.retain_resource_windows(|id| id != {window});\n"
        elif row["page"]:
            db.execute("replace into pages values(:body, :window, :page)", row)
        else:
            db.execute("delete from pages where body = :body and window = :window", row)
        if row["operation"] == "page":
            rust += f"scheduler.set_form_page({json.dumps(row['body'])}, {window}, {row['page']});\n"
        assert [list(record) for record in db.execute("select * from pages order by body, window")] == row["expected"]
        expected = ", ".join(f"({json.dumps(body)}, {json.dumps(pane)}, {page})" for body, pane, page in row["expected"])
        rust += "let pages: Vec<(&str, &str, u32)> = scheduler.bodies.iter().flat_map(|(body, state)| state.form_pages.iter().map(move |(window, page)| (body.as_str(), window.as_str(), *page))).collect();\n"
        rust += f"assert_eq!(pages.as_slice(), &[{expected}]);\n"

projection = json.loads((ticket / "native-tree-projection-owner-cases.json").read_text(encoding="utf-8"))
rust += "let mut scheduler = Scheduler::default();\n"
with sqlite3.connect(":memory:") as db:
    db.execute("create table requests(body, window, key, offset, kind)")
    for row in projection["requests"]:
        db.execute("insert into requests values(:body, :window, :key, :offset, :kind)", row)
        body, window, key, offset = (json.dumps(row[field]) for field in ("body", "window", "key", "offset"))
        rust += f"let body = scheduler.bodies.entry({body}.into()).or_default();\n"
        match row["kind"]:
            case "form":
                rust += f"body.form_pages.insert({window}.into(), {offset});\n"
            case "resource":
                rust += f"body.resource_pages.entry({window}.into()).or_default().insert({key}.into(), {offset});\n"
            case "table":
                rust += f"body.table_viewports.entry({window}.into()).or_default().tables.entry({key}.into()).or_default().rows = Some(Row {{key:{key}.into(),offset:{offset},rows:1}});\n"
            case "body":
                rust += f"body.open.insert({key}.into(), true);\n"
    for scope in projection["scopes"]:
        expected = db.execute("""
            select key, offset from requests
            where window in (select value from json_each(?))
                or (kind = 'body' and body in (select value from json_each(?)))
            order by key
        """, (json.dumps(scope["windows"]), json.dumps(scope["bodies"]))).fetchall()
        assert [list(record) for record in expected] == scope["expected"]
        keys = ", ".join(f"({json.dumps(key)}, {offset})" for key, offset in expected)
        windows, bodies = (", ".join(map(json.dumps, scope[field])) for field in ("windows", "bodies"))
        rust += f"let windows: &[&str] = &[{windows}]; let bodies: &[&str] = &[{bodies}];\n"
        rust += "let mut requests: Vec<_> = scheduler.view_state_fields_for(|id| windows.contains(&id), |id| bodies.contains(&id)).into_iter().map(|request| (request.node_key, request.offset)).collect(); requests.sort();\n"
        rust += f"assert_eq!(requests.iter().map(|(key, offset)| (key.as_str(), *offset)).collect::<Vec<_>>().as_slice(), &[{keys}]);\n"

output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
fixture = output / "native-form-page-lifetime.rs"
program = output / "native-form-page-lifetime"
fixture.write_text(rust + "}\n", encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", "-Adead_code", "-o", str(program), str(fixture)], check=True)
subprocess.run([str(program)], check=True)
print(f"Rust and SQLite agreed on {len(cases)} pane form page transitions and {len(projection['scopes'])} tree projections")
