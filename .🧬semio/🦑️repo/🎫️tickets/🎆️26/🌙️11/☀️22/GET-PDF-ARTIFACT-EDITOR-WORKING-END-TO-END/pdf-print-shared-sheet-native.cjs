const fs = require("node:fs");
const path = require("node:path");
const {spawnSync} = require("node:child_process");

const source = fs.readFileSync(process.argv[2], "utf8");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-print-shared-sheet-cases.json"), "utf8"));
function cut(start, end) {
  const lower = source.indexOf(start), upper = source.indexOf(end, lower + start.length);
  if (lower === -1 || upper === -1) throw Error("missing live source anchor " + start);
  return source.slice(lower, upper);
}
function change(text, before, after) {
  if (text.split(before).length !== 2) throw Error("missing or repeated change anchor");
  return text.replace(before, after);
}

const liveSvg = cut("pub fn export_svg(", "/// 🖼️ One page being drawn");
const livePrint = cut("pub fn print_effects(", "//#endregion 📤️Export");
const liveFiles = cut("pub fn export_files(", "/// 📥️ The downloads");
const originalViewport = "    let viewports = sheet.viewports();";
const sharedViewport = "    export_svg_on_sheet(snapshot, &sheet, pages, locale)\n}\n\nfn export_svg_on_sheet(snapshot: &PdfSnapshot, sheet: &PageSheet, pages: std::ops::Range<usize>, locale: Locale) -> Result<String, Fault> {\n" + originalViewport;
const originalPaint = "canvas_paint_range(snapshot, &sheet, pages.clone()";
const sharedPaint = "canvas_paint_range(snapshot, sheet, pages.clone()";
const originalPrint = "    let printed: Result<Vec<String>, Fault> = chosen.into_iter().map(|page| export_svg(snapshot, page..page + 1, Locale::En)).collect();";
const printWithSheet = "    let sheet = PageSheet::arranged(snapshot, PageLayout::COLUMN);\n    let printed: Result<Vec<String>, Fault> = chosen.into_iter().map(|page| export_svg_on_sheet(snapshot, &sheet, page..page + 1, Locale::En)).collect();";
const mounted = liveSvg.includes("fn export_svg_on_sheet(");
if (process.argv.includes("--mounted") && !mounted) throw Error("The shared sheet is not mounted");
const baselineSvg = mounted ? change(change(liveSvg, sharedViewport, originalViewport), sharedPaint, originalPaint) : liveSvg;
const baselinePrint = mounted ? change(livePrint, printWithSheet, originalPrint) : livePrint;
const sharedSvg = mounted ? liveSvg : change(change(baselineSvg, originalViewport, sharedViewport), originalPaint, sharedPaint);
const sharedPrint = mounted ? livePrint : change(baselinePrint, originalPrint, printWithSheet);
const core = [
  "use std::ops::{Index, Range}; use std::sync::atomic::{AtomicUsize, Ordering};",
  "static PLACEMENTS: AtomicUsize = AtomicUsize::new(0); static PAINTS: AtomicUsize = AtomicUsize::new(0);",
  "type Fault=String; fn fault(value:impl Into<String>)->Fault{value.into()}",
  "const PRINT_COMMAND_ID: &str = \"os.print-document\";",
  "macro_rules! json { ({ \"pages\": $expr:expr })=>{$expr}; }",
  "mod semio_framework_value { pub struct DslValue(pub Vec<String>); impl From<Vec<String>> for DslValue { fn from(pages:Vec<String>)->Self{Self(pages)} } }",
  "mod semio_plugin { pub enum Effect { ReplayShellCommand { action_id:String, args:Option<super::semio_framework_value::DslValue> } } }",
  "struct PdfSnapshot{pages:Vec<[f64;2]>}; #[derive(Clone,Copy)] struct Viewport([f64;4]);",
  "impl Viewport{fn clip_rect(&self)->[f64;4]{self.0}}",
  "struct PageSheet(Vec<Viewport>); struct PageLayout; impl PageLayout{const COLUMN: Self = Self;}",
  "impl PageSheet{fn arranged(s:&PdfSnapshot,_:PageLayout)->Self{let mut top=0.0;Self(s.pages.iter().map(|&[w,h]| {PLACEMENTS.fetch_add(1,Ordering::Relaxed);let v=Viewport([0.0,top,w,h]);top+=h+16.0;v}).collect())} fn viewports(&self)->&[Viewport]{&self.0}}",
  "enum Locale{En} struct Layer(String); impl Layer{fn as_str(&self)->Option<&str>{Some(&self.0)}} impl Index<&str> for Layer{type Output=Self;fn index(&self,_:&str)->&Self{self}}",
  "struct Paint{layers:Vec<Layer>} fn canvas_paint_range(_: &PdfSnapshot,_: &PageSheet,pages:Range<usize>,_: impl Iterator<Item=()>,_: Locale)->Paint {PAINTS.fetch_add(1,Ordering::Relaxed);Paint{layers:pages.flat_map(|p| [Layer(format!(\"p{p}:paper\")),Layer(format!(\"p{p}:preserved\"))]).collect()}}",
  "fn svg_layer(l:&Layer,_:&mut String,_:&mut usize)->String{format!(\"<g id=\\\"{}\\\"/>\",l.0)}",
  "fn text_overlay(_: &PdfSnapshot,page:usize,v:Viewport)->String{format!(\"<text x=\\\"{}\\\" y=\\\"{}\\\">Page {page}</text>\",v.0[0],v.0[1]+24.0)}",
  "struct OutputFile{name:String,mime_type:&\x27static str,bytes:Vec<u8>}",
  "fn page_number(page:usize)->usize{page+1} fn export_text(_: &PdfSnapshot,_:Range<usize>)->String{String::new()}",
  "fn result(r:Result<Vec<semio_plugin::Effect>,Fault>)->Result<Vec<String>,Fault> { r.map(|mut e| match e.remove(0) { semio_plugin::Effect::ReplayShellCommand {action_id,args}=>{assert_eq!(action_id,PRINT_COMMAND_ID);args.unwrap().0} }) }",
].join("\n");
const tests = fixture.map((test, ordinal) => {
  const invalid = Boolean(test.fault);
  return [
    "#[test] fn print_case_" + ordinal + "() {",
    "  let s=PdfSnapshot{pages:(0.." + test.count + ").map(|i|if i%2==0 {[612.0,792.0]}else{[842.0,595.0]}).collect()};",
    "  let chosen=&[" + test.chosen.join(",") + "];",
    "  PLACEMENTS.store(0,Ordering::Relaxed); PAINTS.store(0,Ordering::Relaxed);",
    "  let old=result(old::print_effects(&s,chosen));",
    "  assert_eq!(PLACEMENTS.load(Ordering::Relaxed)," + test.oldPlacements + ");",
    "  assert_eq!(PAINTS.load(Ordering::Relaxed)," + test.renders + ");",
    "  PLACEMENTS.store(0,Ordering::Relaxed); PAINTS.store(0,Ordering::Relaxed);",
    "  let next=result(next::print_effects(&s,chosen));",
    "  assert_eq!(old,next); assert_eq!(next.is_err()," + invalid + ");",
    "  assert_eq!(PLACEMENTS.load(Ordering::Relaxed)," + test.newPlacements + ");",
    "  assert_eq!(PAINTS.load(Ordering::Relaxed)," + test.renders + ");",
    "  PLACEMENTS.store(0,Ordering::Relaxed);",
    "  let files=next::export_files(&s,\"svg\",chosen);",
    "  if chosen.is_empty() && s.pages.is_empty() || " + invalid + " { assert!(files.is_err()); } else {",
    "    let files=files.unwrap(); assert_eq!(files.len(),if chosen.is_empty(){1}else{chosen.len()});",
    "    assert!(files.iter().all(|file| file.mime_type==\"image/svg+xml\" && !file.bytes.is_empty()));",
    "    assert_eq!(PLACEMENTS.load(Ordering::Relaxed),s.pages.len());",
    "  }",
    "}",
  ].join("\n");
});
const rust = [
  core, "mod old { use super::*;", baselineSvg, baselinePrint, "}",
  "mod next { use super::*;", sharedSvg, sharedPrint, liveFiles, "}", ...tests,
].join("\n").replace("struct PdfSnapshot{pages:Vec<[f64;2]>};", "struct PdfSnapshot{pages:Vec<[f64;2]>}");
const check = process.argv.includes("--check");
if (check || process.argv.includes("--parse")) {
  const flags = check ? ["--test", "-Awarnings", "-Zno-codegen"] : ["-Zparse-crate-root-only=yes"];
  const verified = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "fixture", "--edition=2021", ...flags, "-"],
    { input: rust, stdio: ["pipe", "inherit", "inherit"] });
  if (verified.status !== 0) throw Error("detached Rust source query failed");
  console.log(check ? "Pinned Rust type-checked the exact extracted fixture without code generation" :
    "Pinned Rust parsed the exact extracted fixture in memory");
  process.exit(0);
}
if (!process.argv.includes("--run")) {
  console.log("Extracted exact SVG and print functions with seven neutral placement cases");
  process.exit(0);
}
const temp = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "print-sheet-"));
try {
  const input = path.join(temp, "fixture.rs");
  const bin = path.join(temp, process.platform === "win32" ? "fixture.exe" : "fixture");
  fs.writeFileSync(input, rust);
  const compiled = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", "-Awarnings", input, "-o", bin], {stdio:"inherit"});
  if (compiled.status !== 0) throw Error("detached Rust compile failed");
  const tested = spawnSync(bin, ["--test-threads=1"], {stdio:"inherit"});
  process.exitCode = tested.status ?? 1;
} finally {
  fs.rmSync(temp, {recursive:true});
}
