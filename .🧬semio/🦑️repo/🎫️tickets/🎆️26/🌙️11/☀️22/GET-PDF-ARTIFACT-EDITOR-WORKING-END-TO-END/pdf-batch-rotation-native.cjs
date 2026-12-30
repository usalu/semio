const { spawnSync } = require("node:child_process");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const file = join(process.argv[2], "✍️authoring", "🦀️.rs");
const source = readFileSync(file, "utf8");
const first = source.indexOf("pub fn batch_pages(");
const last = source.indexOf('    if op == "delete" { ensure_pages_remain', first);
if (first < 0 || last < 0) throw Error("The mounted rotation route is missing");
const ports = `
struct Page { rotate: i32 }
pub struct PdfSnapshot { pages: Vec<Page> }
pub type Fault = String;
fn fault(detail: &str) -> Fault { detail.to_owned() }
pub enum PdfMutation { SetPageRotation(SetPageRotation) }
pub struct SetPageRotation { index: usize, rotation: u16 }
`;
const tests = `
#[test]
fn rotations_admit_all_pages_without_a_working_snapshot() {
    let source = PdfSnapshot { pages: [i32::MAX, 270, i32::MIN].into_iter().map(|rotate| Page { rotate }).collect() };
    let rotations = batch_pages(&source, "left", &[2, 0, 1, 2]).unwrap();
    let values = rotations.into_iter().map(|PdfMutation::SetPageRotation(value)| (value.index, value.rotation)).collect::<Vec<_>>();
    assert_eq!(values, [(0, 37), (1, 180), (2, 142)]);
    assert!(batch_pages(&source, "right", &[0, 3]).is_err());
    assert!(batch_pages(&source, "right", &[]).is_err());
}
`;
const options = ["run", "nightly-2026-07-20", "rustc", "--edition=2021"];
const parsed = spawnSync("rustup", [...options, "-Zparse-crate-root-only=yes", file], { encoding: "utf8" });
if (parsed.error || parsed.status !== 0) throw Error(parsed.error ?? parsed.stderr);
const candidate = ports + source.slice(first, last) + 'Err(fault("fixture only checks rotations"))\n}\n' + tests;
const checked = spawnSync("rustup", [...options, "--crate-name", "pdf_batch_rotation_fixture", "--test", "-Zno-codegen", "-"], { input: candidate, encoding: "utf8" });
if (checked.error || checked.status !== 0) throw Error(checked.error ?? checked.stderr);
console.log("Pinned Rust parsed mounted authoring and type-checked the exact batch-rotation branch and refusal controls");
