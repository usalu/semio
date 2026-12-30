import csv
from pathlib import Path
import sqlite3
import subprocess
import sys

editor = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor")
owner = editor / "🔎️find/🪟️view"
with (owner / "engagement.tsv").open() as stream:
    cases = list(csv.DictReader(stream, delimiter="\t"))
with sqlite3.connect(":memory:") as oracle:
    oracle.execute("create table routed(tool primary key, action, needs_locale)")
    oracle.executemany("insert into routed values (?,?,?)", [("findCells", "find-cells", 0), ("goToCell", "go-to-cell", 1)])
    for case in cases:
        row = oracle.execute("select action, needs_locale from routed where tool = :tool", case).fetchone()
        assert (row[0] if row else "-") == case["action"]
        assert bool(row) == (case["localized_input"] != "-")

generated = Path(sys.argv[1])
harness = generated / "xlsx-navigation-engagement.rs"
binary = harness.with_suffix("")
harness.write_text(r'''
#![allow(dead_code)]
extern crate self as semio_plugin;
extern crate self as semio_ui_locale;

#[derive(Clone, Copy)]
pub enum Locale { En, De }
impl Locale {
    fn as_str(self) -> &'static str { match self { Self::En => "en", Self::De => "de" } }
}
#[derive(Debug, PartialEq)]
pub enum DslValue { String(String), Object(Vec<(String, DslValue)>) }
impl DslValue {
    fn object(entries: impl IntoIterator<Item = (String, DslValue)>) -> Self { Self::Object(entries.into_iter().collect()) }
}
pub struct ActionDescriptor { pub controller_id: String, pub action: String, pub args: Option<DslValue> }
pub struct WindowEngagementInput {
    pub id: Option<String>,
    pub placeholder: Option<String>,
    pub value: Option<String>,
    pub disabled: Option<bool>,
    pub on_change: Option<ActionDescriptor>,
    pub on_submit: Option<ActionDescriptor>,
    pub on_repeat_last: Option<ActionDescriptor>,
    pub on_abort: Option<ActionDescriptor>,
}
pub struct WindowEngagement {
    pub session_active: Option<bool>,
    pub options: Option<()>,
    pub input: Option<WindowEngagementInput>,
    pub control: Option<()>,
    pub controls: Option<()>,
    pub status: Option<()>,
    pub possible_engagements: Option<()>,
    pub requested_utility: Option<()>,
}
mod navigation {
    mod job {
        pub const ACTION: &str = "find-cells";
        pub const GOTO_ACTION: &str = "go-to-cell";
    }
    #[path = "''' + str((owner / "🦀️.rs").resolve()) + '''"]
    mod view;
}
''')
subprocess.run(["rustc", "--edition=2021", "--crate-name", "xlsx_navigation_engagement", "--test", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"{len(cases)} view routes matched the Rust owner and independent SQLite dispatch")
