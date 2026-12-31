"""🪟 Verify the hosted document's native paint and retention address."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
staging = Path(sys.argv[1])
leases = (staging / "📄️docs/⚙️settings-and-dock-persistence/🦀️.rs").read_text(encoding="utf-8")
docs = (staging / "📄️docs/🧩️session-and-topology/🦀️.rs").read_text(encoding="utf-8")
dock = (staging / "⚓️dock/⚙️settings-and-dock-persistence/🦀️.rs").read_text(encoding="utf-8")


def extract(source, start, end="\n\n"):
    """✂️ Take a complete production function."""
    first = source.index(start)
    return source[first:source.index(end, first)]


rust = """
use std::collections::BTreeMap;

struct WindowInstance { id: String }
struct View { window_id: Option<String>, window_instances: Vec<WindowInstance> }
struct Session { view_state: View }
type UiDocumentLease = &'static str;
struct DocumentState {
    spawned_session: Option<Session>,
    window_ui: BTreeMap<String, UiDocumentLease>,
    panel_documents: BTreeMap<String, UiDocumentLease>,
}
struct Dock { primary: bool }
impl Dock {
    fn collect_window_ids(&self) -> Vec<String> { self.primary.then_some("primary-pane".into()).into_iter().collect() }
    fn window_kind_id(&self, id: &str) -> Option<&str> { (self.primary && id == "primary-pane").then_some("canvas") }
}
struct ShellDockState { dock: Dock }
"""
rust += "\nimpl DocumentState {\n"
if "pub fn hosted_window_id" in docs:
    rust += extract(docs, "    pub fn hosted_window_id") + "\n"
for method in ("take_window_document", "restore_window_document"):
    rust += extract(leases, f"    pub fn {method}") + "\n"
rust += "}\nimpl ShellDockState {\n"
for method in ("hosted_body_window_id", "live_window_ids"):
    rust += extract(dock, f"    pub fn {method}") + "\n"
rust += """
}

fn check(primary: bool, hosted: Option<&str>, mounted: bool, request: &str, body: Option<&str>, live: &[&str], visible: Option<&str>) {
    let dock = ShellDockState { dock: Dock { primary } };
    let mut docs = DocumentState {
        spawned_session: hosted.map(|id| Session {
            view_state: View {
                window_id: Some(id.into()),
                window_instances: if mounted { vec![WindowInstance { id: id.into() }] } else { Vec::new() },
            },
        }),
        window_ui: primary.then_some(("primary-pane".into(), "host")).into_iter().chain(hosted.filter(|id| mounted && !(primary && *id == "primary-pane")).map(|id| (id.into(), "guest"))).collect(),
        panel_documents: BTreeMap::new(),
    };
    assert_eq!(dock.hosted_body_window_id(&docs), visible);
    let taken = docs.take_window_document(request);
    assert_eq!(taken, body, "{request} with hosted {hosted:?}");
    if let Some(document) = taken {
        docs.restore_window_document(request, document);
        assert_eq!(docs.take_window_document(request), body);
        docs.restore_window_document(request, document);
    }
    let mut retained = dock.live_window_ids(&docs);
    retained.sort();
    assert_eq!(retained, live);
}
fn main() {
"""

cases = json.loads((ticket / "native-hosted-body-owner-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for row in cases:
        db.execute("drop table if exists panes")
        db.execute("create table panes as select 'primary-pane' as id, 'host' as body where :primary union all select :hosted, 'guest' where :mounted and not (:primary and :hosted = 'primary-pane')", row)
        retained = list(db.execute("select id, min(body) from panes group by id having count(*) = 1 order by id"))
        assert [pane for pane, _ in retained] == row["live"]
        assert dict(retained).get(row["request"]) == row["body"]
        literal = "check(" + ", ".join(
            ("None" if row[key] is None else f"Some({json.dumps(row[key])})") if key in ("hosted", "body") else json.dumps(row[key])
            for key in ("primary", "hosted", "mounted", "request", "body")
        )
        visible = next((f"Some({json.dumps(pane)})" for pane, body in retained if body == "guest"), "None")
        rust += literal + ", &" + json.dumps(row["live"]) + f", {visible});\n"

output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
fixture = output / "native-hosted-body-owner.rs"
program = output / "native-hosted-body-owner"
fixture.write_text(rust + "}\n", encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", "-Adead_code", "-o", str(program), str(fixture)], check=True)
subprocess.run([str(program)], check=True)
print(f"Rust and SQLite agreed on {len(cases)} hosted body owner cases")
