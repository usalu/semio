const { readFileSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const { spawnSync } = require("node:child_process");
const assert = require("node:assert/strict");
const Ajv2020 = require("ajv/dist/2020");
const fromTicket = name => readFileSync(join(__dirname, name), "utf8");
const fixture = JSON.parse(fromTicket("compare-visual-scan-fixtures.json"));
const validate = new Ajv2020({strict: true}).compile(JSON.parse(fromTicket("compare-visual-scan-fixtures.schema.json")));
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const impossible = structuredClone(fixture);
impossible[0].budget = 0;
assert.equal(validate(impossible), false);
const expected = value => value === null
  ? "None"
  : "Some(VisualDifference { bounds: [" + value.bounds + "], changed_pixels: " + value.changedPixels + " })";
const checks = fixture.map(row => {
  const [width, height] = row.size;
  const edits = row.edits.map(edit => {
    const [x, y] = edit.coordinate;
    assert.ok(x < width && y < height, row.name);
    const start = 4 * (y * width + x);
    return "after[" + start + ".." + (start + 4) + "].copy_from_slice(&[" + edit.rgba + "]);";
  }).join("\n");
  return "{ let before = vec![255; " + (width * height * 4) + "]; let " + (edits ? "mut " : "") + "after = before.clone();\n" + edits
    + "\nverify(" + width + "," + height + ",before,after," + row.budget + "," + expected(row.expected) + "); }";
}).join("\n");
const source = process.env.PDF_STAGE_TEST_RED === "on" ? "" : fromTicket("compare-visual-scan.rs");
const body = [
source,
"fn verify(width: usize, height: usize, before: Vec<u8>, after: Vec<u8>, budget: usize, expected: Option<VisualDifference>) {",
"    let mut scan = VisualScan::new(width, height, before, after).unwrap();",
"    let budget = NonZeroUsize::new(budget).unwrap(); let mut previous = 0;",
"    loop {",
"        match scan.step(budget) {",
"            ScanStep::Progress { scanned, total } => {",
"                assert!(scanned > previous); assert_eq!(scanned - previous, budget.get());",
"                assert_eq!(total, width * height); assert!(scanned < total); previous = scanned;",
"            },",
"            ScanStep::Complete(difference) => {",
"                assert!((1..=budget.get()).contains(&(width * height - previous))); assert_eq!(difference, expected);",
"                assert_eq!(scan.step(budget), ScanStep::Complete(expected)); break;",
"            },",
"        }",
"    }",
"}",
"fn main() {",
checks,
"for budget in [239, 240, 241, 4096] {",
'    verify(240,180,include_bytes!("compare-visual-scan/before-0.rgba").to_vec(),include_bytes!("compare-visual-scan/after-0.rgba").to_vec(),budget,Some(VisualDifference { bounds: [30,60,90,100], changed_pixels: 2400 }));',
'    verify(240,180,include_bytes!("compare-visual-scan/before-1.rgba").to_vec(),include_bytes!("compare-visual-scan/after-1.rgba").to_vec(),budget,None);',
"}",
"for (width,height,before,after) in [(0,1,0,0),(1,0,0,0),(1,1,3,4),(1,1,4,5),(usize::MAX,2,0,0),(usize::MAX/2,1,0,0)] {",
"    assert!(VisualScan::new(width,height,vec![0;before],vec![0;after]).is_none());",
"}",
"}"
].join("\n");
const output = join(__dirname, "🗑️generated");
const sourcePath = join(output, "compare-visual-scan-check.rs");
const binary = join(output, process.platform === "win32" ? "compare-visual-scan-check.exe" : "compare-visual-scan-check");
writeFileSync(sourcePath, body);
const run = (executable, args) => spawnSync(executable, args, { stdio: "inherit" }).status;
assert.equal(run("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", sourcePath, "-o", binary]), 0);
assert.equal(run(binary, []), 0);
console.log("Rust verified", fixture.length, "neutral vectors, two PDF-rendered pages at four budgets, and six invalid allocation/shape cases.");
