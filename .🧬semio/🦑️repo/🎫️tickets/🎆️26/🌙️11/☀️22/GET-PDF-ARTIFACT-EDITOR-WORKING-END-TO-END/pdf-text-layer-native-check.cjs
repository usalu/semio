const { readFileSync } = require("node:fs");
const { spawnSync } = require("node:child_process");
const { join } = require("node:path");

const page = process.argv[2];
const extract = (name, start, end) => {
  const source = readFileSync(join(page, name, "🦀️.rs"), "utf8");
  const from = source.indexOf(start), to = source.indexOf(end, from);
  if (from < 0 || to < 0) throw Error("Missing mounted excerpt in " + name);
  return source.slice(from, to);
};
const rows = extract("♿️text-layer", "struct TextRow", "/// ♿️ The accessible");
const parts = extract("🔤️text-selection", "fn selected_parts", "/// 🖍️ One page");
const report = extract("🔤️text-selection", "fn selection_preview(", "/// 🖱️ One pointer");

const ports = `
#![allow(dead_code, private_interfaces)]
mod semio_ui_contract {
    pub const TREE_WINDOW_BODY_NODE_BUDGET: usize = 103;
    pub const UI_TEXT_MAX_BYTES: usize = 512;
}
#[derive(Clone, Copy)] enum Locale { De, En }
#[derive(Default)] struct Info { title: Option<String> }
struct MarkInfo { marked: bool }
struct Labels { untitled: String }
struct PdfSnapshot { info: Info, language: Option<String>, mark_info: Option<MarkInfo>, pages: Vec<Page> }
struct Page { content: Vec<()> }
struct Layers;
impl Layers {
    fn new(_: &PdfSnapshot, _: &str) -> Self { Self }
    fn hidden_operators(&self, _: &[()]) {}
    fn hides(&self, _: &PdfSnapshot, _: &Page, _: &Object, _: &()) -> bool { false }
}
struct FontMeasurements;
impl FontMeasurements { fn new(_: &PdfSnapshot) -> Self { Self } }
enum ObjectKind { Text, Vector, Image, Form, Shading, Annotation }
struct Object { id: String, kind: ObjectKind, text: String }
fn page_number(i: usize) -> usize { i + 1 }
fn page_objects(_: &PdfSnapshot, _: usize, _: &Page, _: &mut FontMeasurements) -> Vec<Object> { Vec::new() }
fn link_annotation(_: &PdfSnapshot, _: &str) -> Option<()> { None }
fn follow_target(_: &PdfSnapshot, _: &str) -> Option<()> { None }
fn pdf_editor_labels(_: Locale) -> Labels { Labels { untitled: String::new() } }
fn pick(_: Locale, text: &str, _: &str) -> String { text.to_owned() }
fn pick_label(_: Locale, text: &'static str, _: &'static str) -> &'static str { text }
const TEXT_TOOL: &str = "text";
struct Caret { page: usize }
struct TextSelection;
impl TextSelection {
    fn is_empty(&self) -> bool { false }
    fn ordered(&self) -> (Caret, Caret) { (Caret { page: 0 }, Caret { page: 1 }) }
}
struct TextGesture { selection: TextSelection }
impl TextGesture { fn decode(_: &str) -> Option<Self> { None } }
struct ViewState { gesture: String, placement: String }
struct PageSheet;
impl PageSheet { fn of(_: &PdfSnapshot, _: &ViewState) -> Self { Self } }
struct PageText;
impl PageText { fn text(&self, _: std::ops::Range<usize>) -> String { String::new() } }
fn covered_pages(_: &PdfSnapshot, _: &PageSheet, _: &TextSelection) -> std::iter::Empty<(usize, PageText, std::ops::Range<usize>)> { std::iter::empty() }
`;
const result = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "pdf_text_layer_fixture", "--edition=2021", "--test", "-Zno-codegen", "-"], { input: ports + rows + parts + report, encoding: "utf8" });
if (result.error) throw result.error;
if (result.status !== 0) throw Error(result.stderr);
console.log("Mounted text layer and selection-report bodies pass the pinned zero-codegen type check");
