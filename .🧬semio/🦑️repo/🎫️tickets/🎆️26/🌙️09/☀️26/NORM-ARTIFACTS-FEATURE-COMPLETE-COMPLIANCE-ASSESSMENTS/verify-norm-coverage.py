from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
rows = json.loads((ticket/"norm-coverage-disclosure.json").read_text())
source = Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/📚️catalogue-and-inspection/🦀️.rs").read_text()
parts = [("/// 📚️ One column","/// 📋️ Current assessment"),("/// 🧭️ The spec trace","fn check_trace_action"),("fn render_catalogue_unmodelled_row","fn catalogue_case_subject_matches")]
production = "\n".join(source[source.index(start):source.index(end)] for start,end in parts)
shim = r'''
extern crate self as semio_s_plugin_norm_compliance;
#[derive(Clone, Copy)] pub enum Locale { En, De }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct SpecText { en: &'static str, de: &'static str }
impl SpecText {
    pub fn resolve(&self, locale: &Locale) -> &'static str { match locale {Locale::En => self.en, Locale::De => self.de} }
}
#[derive(Clone, Copy)] pub enum Realisation { Check(&'static [&'static str]), Data(&'static str), DesignCase(&'static str), NotModelled(SpecText) }
pub struct SpecTrace { id: &'static str, clause: &'static str, entity: &'static str, realisation: Realisation, description: SpecText }
pub struct SpecTraceTable { standard: &'static str, items: Vec<SpecTrace> }
pub struct SpecTraceSection { id: &'static str, designation: Option<&'static str>, title: SpecText, rows: Vec<usize> }
#[derive(Clone, Debug, PartialEq)] pub struct ClauseId;
impl ClauseId { fn new(_: &str, _: &str, _: &str) -> Self { Self } }
pub fn designator(value: &str, _: &Locale) -> String { value.into() }
fn chrome(en: &str, de: &str, locale: Locale) -> String { match locale { Locale::En => en, Locale::De => de }.into() }
type BuiltNode = ui::Item;
type UiAssemblyResult<T> = Result<T, String>;
fn ui_error(value: &str) -> String { value.into() }
fn norm_ui_label(value: impl Into<String>) -> UiAssemblyResult<String> { Ok(value.into()) }
fn render_text_chunks(value: &str) -> UiAssemblyResult<BuiltNode> { Ok(ui::tree_item(value.into())) }
struct TreeWindows<'a> { visible: bool, label: &'a str }
mod ui {
    pub struct Item { pub id: String, pub label: String, pub open: bool, pub children: Vec<Item> }
    pub fn tree_item(label: String) -> Item { Item { id: String::new(), label, open: false, children: Vec::new() } }
    impl Item {
        pub fn try_id(mut self, id: impl AsRef<str>) -> Result<Self, ()> { self.id = id.as_ref().into(); Ok(self) }
        pub fn default_open(mut self, open: bool) -> Self { self.open = open; self }
        pub fn try_child(mut self, child: Item) -> Result<Self, ()> { self.children.push(child); Ok(self) }
        pub fn try_build(self) -> Result<Self, ()> { Ok(self) }
    }
}
mod semio_plugin {
    use super::*;
    pub fn tree_window_indexed_item(w: &TreeWindows<'_>, mut root: ui::Item, id: &str, default_open: bool, count: usize, mut child: impl FnMut(usize) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
        assert_eq!(root.id, id);
        assert!(root.label.contains(w.label));
        assert!(!default_open);
        assert_eq!(count, 1);
        if w.visible { root.children.push(child(0)?); }
        Ok(root)
    }
}
fn run(section: &'static str, id: &'static str, clause: &'static str, description: SpecText, reason: SpecText, coverage_id: &str) {
    let source = SpecTraceTable {standard: "standard", items: vec![SpecTrace {id, clause, entity: "", realisation: Realisation::NotModelled(reason), description}]};
    let section = SpecTraceSection {id: section, designation: None, title: description, rows: vec![0]};
    let tables = spec_trace_section_tables(&source, &[section]);
    let row = &tables[0].rows[0];
    assert!(matches!(row.cells[4], CatalogueCell::Unmodelled(value) if value == reason));
    for (locale, label, title) in [(Locale::En,"Not modelled","Coverage limits"),(Locale::De,"Nicht modelliert","Grenzen der Abdeckung")] {
        let closed = render_catalogue_unmodelled_row(&tables[0], row, reason, locale, &TreeWindows {visible: false, label}).unwrap();
        assert!(!closed.open && closed.children.is_empty());
        let shown = render_catalogue_unmodelled_row(&tables[0], row, reason, locale, &TreeWindows {visible: true, label}).unwrap();
        let coverage = &shown.children[0];
        assert_eq!(coverage.id, coverage_id);
        assert_eq!(coverage.label, title);
        assert!(coverage.open);
        let details = &coverage.children[0].label;
        let reason = reason.resolve(&locale);
        assert!(details.starts_with(reason));
        assert_eq!(details.matches(reason).count(), 1, "{details}");
    }
}
'''
checks = []
def quote(value):
    return json.dumps(value,ensure_ascii=False)
def pair(value):
    return "SpecText { en: "+quote(value["en"])+", de: "+quote(value["de"])+" }"
with sqlite3.connect(":memory:") as connection:
    for row in rows:
        authored=next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*"+row["family"]))/"🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json"
        section, reason_en, reason_de, description_en, description_de, coverage_id = connection.execute("""
            SELECT section.value ->> '$.id', item.value ->> '$.realisation.reason.en', item.value ->> '$.realisation.reason.de',
                   item.value ->> '$.description.en', item.value ->> '$.description.de',
                   'norm-catalogue.table-spec-trace-' || (section.value ->> '$.id') || '.' || id.value || '.coverage'
            FROM json_each(?1,'$.sections') section, json_each(section.value,'$.specIds') id, json_each(?1,'$.items') item
            WHERE id.value=?2 AND item.value ->> '$.id'=id.value AND item.value ->> '$.realisation.kind'='not-modelled'
        """,(authored.read_text(),row["id"])).fetchone()
        assert row["closed"] and (section,reason_en,reason_de)==(row["section"],row["reason"]["en"],row["reason"]["de"])
        assert (description_en, description_de)==(row["description"]["en"],row["description"]["de"])
        params=[quote("spec-trace-"+section),quote(row["id"]),quote(row["clause"]),pair(row["description"]),pair(row["reason"]),quote(coverage_id)]
        checks.append("run("+", ".join(params)+");")
out = ticket/"🗑️generated"
out.mkdir(exist_ok=True)
compiler = next((Path.home()/".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
with tempfile.TemporaryDirectory(prefix="c-",dir=out) as short:
    scratch = Path(short)
    rust = scratch/"w.rs"
    rust.write_text(shim+production+"\nfn main() {\n"+"\n".join(checks)+"\n}\n")
    executable = scratch/"w"
    subprocess.run([compiler,"--edition=2021",rust,"-o",executable],check=True)
    subprocess.run([executable],check=True)
print(f"{len(rows)} authored rows matched independent SQLite and production Rust coverage rendering in both locales.")
