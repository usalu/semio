const fs = require("node:fs");
const path = require("node:path");
const {spawnSync} = require("node:child_process");
const source = fs.readFileSync(process.argv[2], "utf8");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-nearest-line-cases.json"), "utf8"));
const candidate = fs.readFileSync(path.join(__dirname, "pdf-nearest-line-candidate.txt"), "utf8").trimEnd();
const cut = (first, last) => {
  const lower = source.indexOf(first);
  const upper = source.indexOf(last, lower + first.length);
  if (lower === -1 || upper === -1) throw Error("missing source anchor " + first);
  return source.slice(lower, upper);
};
const nearest = cut("    fn nearest(", "    /// 🖱️ The boundary").trimEnd();
const baseline = process.argv.includes("--baseline");
const mounted = process.argv.includes("--mounted");
if (mounted && nearest !== candidate) throw Error("mounted nearest differs from candidate");
if (baseline && nearest === candidate) throw Error("original nearest is no longer live");
const selectedNearest = baseline || mounted ? nearest : candidate;
const distance = cut("    fn distance(", "    fn nearest(").replace("        let [left, top, right, bottom]", "        VISITS.fetch_add(line.chars.len(), Ordering::Relaxed);\n        let [left, top, right, bottom]");
if (!distance.includes("VISITS.fetch_add")) throw Error("distance counter anchor missing");
const constants = ["ASCENT", "DESCENT"].map(name => source.match(new RegExp("^const " + name + ":[^\\n]+", "m"))?.[0]);
if (constants.some(value => !value)) throw Error("missing geometry constants");
const float = value => String(value) + ".0";
const tests = fixture.map((test, ordinal) => {
  const lines = test.lines.map(([from, row, size, glyphs, rotate]) => "(" + [float(from), float(row), float(size), glyphs, rotate ? "true" : "false"].join(",") + ")").join(",");
  const point = test.point.map(float).join(",");
  const winner = test.winner === null ? "None" : "Some(" + test.winner + ")";
  return [
    "#[test] fn hit_" + ordinal + "() {",
    "  let page = page(&[" + lines + "]);",
    "  let point = [" + point + "];",
    "  let line = page.nearest(point);",
    "  assert_eq!(line.and_then(|held| page.lines.iter().position(|line| std::ptr::eq(line, held))), " + winner + ");",
    "  assert_eq!(VISITS.load(Ordering::Relaxed), " + test.candidateVisits + ", " + JSON.stringify(test.name) + ");",
    "  assert_eq!(page.offset_at(point), " + test.offset + ");",
    "}"
  ].join("\n");
});
const rust = [
  "use std::ops::Range; use std::sync::atomic::{AtomicUsize, Ordering}; static VISITS: AtomicUsize = AtomicUsize::new(0);",
  ...constants,
  cut("#[derive(Clone, Debug, PartialEq)]\npub struct TextChar", "impl PageText {"),
  "impl PageText {", cut("    fn extent(", "    fn point("), distance, selectedNearest, cut("    fn offset_on(", "    /// 🔤️ The word"), "}",
  "fn page(rows: &[(f64, f64, f64, usize, bool)]) -> PageText {",
  "   VISITS.store(0, Ordering::Relaxed);",
  "   let mut page = PageText::default();",
  "   for &(from, baseline, size, glyphs, rotated) in rows {",
  "     let axis = if rotated { [0.0, 1.0] } else { [1.0, 0.0] };",
  "     let start = page.chars.len();",
  "     for glyph in 0..glyphs {",
  "       let left = from + (glyph as f64) * size;",
  "       let project = |along| if rotated { [-baseline, along] } else { [along, baseline] };",
  "       let up = if rotated { [size, 0.0] } else { [0.0, -size] };",
  "       page.chars.push(TextChar { symbol: 'A', start: project(left), end: project(left + size), up });",
  "     }",
  "     page.lines.push(TextLine { chars: start..page.chars.len(), axis });",
  "   }",
  "   page",
  "}", ...tests
].join("\n");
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
  console.log("Extracted exact text geometry, distance and offset methods for " + fixture.length + " native cases");
  process.exit(0);
}
const temp = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "pdf-nearest-"));
try {
  const input = path.join(temp, "fixture.rs");
  const bin = path.join(temp, process.platform === "win32" ? "fixture.exe" : "fixture");
  fs.writeFileSync(input, rust);
  const compile = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--test", input, "-o", bin], {stdio:"inherit"});
  if (compile.status !== 0) throw Error("detached Rust compile failed");
  const run = spawnSync(bin, ["--test-threads=1"], {stdio:"inherit"});
  process.exitCode = run.status ?? 1;
} finally {
  fs.rmSync(temp, {recursive:true});
}
