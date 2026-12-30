const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const file = join(process.argv[2], "📝️page-text", "🦀️.rs");
const source = readFileSync(file, "utf8");
const first = source.indexOf("pub fn page_text_edit_mutations(");
const last = source.indexOf("\n}\n", first);
if (first < 0 || last < 0) throw Error("The mounted page text action is missing");
const ports = `
use std::cell::Cell;
pub type Fault = String;
pub struct PdfMutation(String);
struct Page { value: String, reads: Cell<usize> }
impl Page { fn text(&self) -> String { self.reads.set(self.reads.get() + 1); self.value.clone() } }
pub struct PdfSnapshot { pages: Vec<Page> }
enum PdfFault { InvalidItem, StaleTarget }
fn refuse(_: PdfFault, message: impl Into<String>) -> Fault { message.into() }
mod semio_s_artifact_stdio_contract {
    pub fn require_window_kit_document_revision(prior: &str, rev: &str, label: &str) -> Result<(), String> {
        (prior == rev).then_some(()).ok_or_else(|| label.to_string())
    }
}
fn rewrite_page_text(_: &PdfSnapshot, _: usize, _: &Page, prior: &str, new: &str) -> Result<Option<Vec<PdfMutation>>, Fault> {
    Ok(Some(vec![PdfMutation(format!("{prior} → {new}"))]))
}
fn visible_page_box(_: &Page) -> [f64; 4] { [0., 0., 100., 100.] }
fn insert_object(_: &PdfSnapshot, _: &str, _: usize, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: f64, _: &str) -> Result<Vec<PdfMutation>, Fault> {
    panic!("fixture only uses previously editable text")
}
#[test]
fn unchanged_stale_and_applied_text_share_one_capture_per_call() {
    let source = PdfSnapshot { pages: vec![Page { value: "é🙂".into(), reads: Cell::new(0) }] };
    assert!(page_text_edit_mutations(&source, 0, 0, "wrong", "new").is_err());
    assert_eq!(source.pages[0].reads.get(), 1);
    assert!(page_text_edit_mutations(&source, 0, 0, "é🙂", "é🙂").unwrap().is_empty());
    assert_eq!(source.pages[0].reads.get(), 2);
    let planned = page_text_edit_mutations(&source, 0, 0, "é🙂", "new").unwrap();
    assert_eq!(planned[0].0, "é🙂 → new");
    assert_eq!(source.pages[0].reads.get(), 3);
}
`;
const options = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
const parsed = spawnSync("rustup", [...options, "-Zparse-crate-root-only=yes", file], { encoding: "utf8" });
if (parsed.error || parsed.status !== 0) throw Error(parsed.error ?? parsed.stderr);
const checked = spawnSync("rustup", [...options, "--crate-name", "pdf_page_text_capture", "--test", "-Zno-codegen", "-"], { input: ports + source.slice(first, last + 2), encoding: "utf8" });
if (checked.error || checked.status !== 0) throw Error(checked.error ?? checked.stderr);
console.log("Pinned Rust parsed mounted page text and type-checked the exact admission route and capture controls");
