const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");

const page = process.argv[2];
const route = join(page, "🖱️object-edits", "✍️text-edits", "🦀️.rs");
const operators = join(page, "🧮️content-ops", "🦀️.rs");
const source = readFileSync(operators, "utf8");
const check = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
for (const file of [route, operators]) {
  const parsed = spawnSync("rustup", [...check, "-Zparse-crate-root-only=yes", file], { encoding: "utf8" });
  if (parsed.error || parsed.status !== 0) throw Error(parsed.error ?? parsed.stderr);
}

const bodies = ["replace_shown_text", "restyle_text"].map(name => {
  const start = source.indexOf("pub fn " + name + "(");
  const end = source.indexOf("\n}\n", start);
  if (start < 0 || end < 0) throw Error("Missing mounted function " + name);
  return source.slice(start, end + 2);
}).join("\n");
const ports = `
#[derive(Clone, Debug, PartialEq)]
pub enum PdfOp { Fragment(&'static str), SetFont { name: String, size: f64 } }
pub struct PageObject { end: usize, font: String, font_size: f64, can_restore: bool }
pub type Fault = ();
fn showing(_: &PdfOp, _: &str) -> Result<PdfOp, Fault> { Ok(PdfOp::Fragment("edited")) }
fn text_cursor_after(_: &[PdfOp], object: &PageObject) -> Result<Vec<PdfOp>, Fault> {
    object.can_restore.then_some(vec![PdfOp::Fragment("restore")]).ok_or(())
}
fn show_with_explicit_line(paint: PdfOp, staged: &mut Vec<PdfOp>) -> PdfOp {
    staged.push(PdfOp::Fragment("line"));
    paint
}
#[test]
fn refusal_leaves_the_retained_page_list_intact() {
    for font in ["same", "other"] {
        let mut content = vec![PdfOp::Fragment("original"), PdfOp::Fragment("later")];
        let before = content.clone();
        let mut object = PageObject { end: 0, font: "same".into(), font_size: 12.0, can_restore: false };
        assert!(replace_shown_text(&mut content, &object, "edit", font.into()).is_err());
        assert_eq!(content, before);
        object.can_restore = true;
        assert!(replace_shown_text(&mut content, &object, "edit", font.into()).is_ok());
        assert_ne!(content, before);
        assert_eq!(content.last(), Some(&PdfOp::Fragment("later")));
    }
}
`;
const typed = spawnSync("rustup", [...check, "--crate-name", "pdf_replace_copy_fixture", "--test", "-Zno-codegen", "-"], { input: ports + bodies, encoding: "utf8" });
if (typed.error || typed.status !== 0) throw Error(typed.error ?? typed.stderr);
console.log("Pinned Rust parsed both mounted sources and type-checked both atomic paint-edit functions against fixture ports");
