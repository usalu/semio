const { readFileSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const { spawnSync } = require("node:child_process");
const assert = require("node:assert/strict");
const { diffArrays } = require("diff");
const read = name => readFileSync(join(__dirname, name), "utf8");

function matrixReference(earlier, current) {
  const lengths = Array.from({length: earlier.length + 1}, () => new Uint32Array(current.length + 1));
  for (let row = earlier.length - 1; row >= 0; --row)
    for (let column = current.length - 1; column >= 0; --column)
      lengths[row][column] = earlier[row] === current[column]
        ? lengths[row+1][column+1] + 1
        : Math.max(lengths[row+1][column], lengths[row][column+1]);
  let row = 0, column = 0, trace = "";
  while (row < earlier.length || column < current.length) {
    if (row < earlier.length && column < current.length && earlier[row] === current[column]) {
      trace += "P";
      ++row;
      ++column;
    } else if (column === current.length || (row < earlier.length && lengths[row+1][column] >= lengths[row][column+1])) {
      trace += "R";
      ++row;
    } else {
      trace += "A";
      ++column;
    }
  }
  return trace;
}

const fixtures = JSON.parse(read("compare-word-alignment-cases.json"));
for (const row of fixtures) assert.equal(matrixReference(row.earlier, row.current), row.trace, row.name);
const sequences = [[], ["a"], ["b"]];
for (let length = 2; length <= 5; ++length)
  sequences.push(...Array.from({ length: 1 << length }, (_, code) => Array.from({ length }, (_, bit) => code & (1 << bit) ? "a" : "b")));
const checks = [...fixtures];
for (const earlier of sequences)
  for (const current of sequences) checks.push({earlier, current, trace: matrixReference(earlier, current)});
for (const {earlier, current, trace} of checks) {
  const editCount = diffArrays(earlier, current).reduce((count, row) => count + (row.added || row.removed ? row.count : 0), 0);
  assert.equal(earlier.length + current.length - 2 * Array.from(trace).filter(op => op === "P").length, editCount);
}
const quoted = row => "&[" + row.map(value => JSON.stringify(value)).join(",") + "]";
const source = [
process.env.PDF_STAGE_TEST_RED === "on" ? "" : read("compare-word-alignment.rs"),
"fn verify(earlier: &[&str], current: &[&str], expected: &str, budget: usize) {",
"    let mut alignment = WordAlignment::new(earlier, current, 4_000_000).unwrap();",
"    let budget = std::num::NonZeroUsize::new(budget).unwrap();",
"    let total = earlier.len() * current.len();",
"    assert_eq!(alignment.work_state(), (0, total));",
"    assert_eq!(alignment.retained_row_width(), earlier.len().min(current.len()) + 1);",
"    let mut visited = 0;",
"    loop {",
"        let done = alignment.fill(budget);",
"        let next = alignment.work_state().0;",
"        assert_eq!(next - visited, budget.get().min(total - visited));",
"        visited = next;",
"        if done { break; }",
"        assert!(alignment.direction(0, 0).is_none());",
"    }",
"    let (mut row, mut column, mut trace) = (0, 0, String::new());",
"    while row < earlier.len() || column < current.len() {",
"        match alignment.direction(row, column).unwrap() {",
"            WordDirection::Pair => { assert_eq!(earlier[row], current[column]); row += 1; column += 1; trace.push('P'); },",
"            WordDirection::Remove => { row += 1; trace.push('R'); },",
"            WordDirection::Add => { column += 1; trace.push('A'); },",
"        }",
"    }",
"    assert_eq!(trace, expected);",
"    assert!(alignment.direction(row, column).is_none());",
"}",
"fn main() {",
...Array.from({length: Math.ceil(checks.length / 128)}, (_, index) => "verify_group_" + index + "();"),
'let earlier = vec!["a"; 2000]; let current = vec!["b"; 2000];',
'assert!(WordAlignment::new(&earlier, &current, 3_999_999).is_none());',
'let mut alignment = WordAlignment::new(&earlier, &current, 4_000_000).unwrap();',
"assert_eq!(alignment.retained_row_width(), 2001);",
"while !alignment.fill(std::num::NonZeroUsize::new(8192).unwrap()) {}",
"assert_eq!(alignment.work_state(), (4_000_000,4_000_000));",
"assert_eq!(alignment.direction(0, 0), Some(WordDirection::Remove));",
"assert_eq!(alignment.direction(2000, 0), Some(WordDirection::Add));",
"}",
...Array.from({length: Math.ceil(checks.length / 128)}, (_, index) => "fn verify_group_" + index + "() {\n"
  + checks.slice(index * 128, (index + 1) * 128).map(({earlier, current, trace}, i) =>
    "verify(" + quoted(earlier) + "," + quoted(current) + "," + JSON.stringify(trace) + "," + (1 + i % 17) + ");"
  ).join("\n") + "\n}"),
].join("\n");
const output = join(__dirname, "🗑️generated");
const sourcePath = join(output, "compare-word-alignment-check.rs");
const binary = join(output, process.platform === "win32" ? "compare-word-alignment-check.exe" : "compare-word-alignment-check");
writeFileSync(sourcePath, source);
const run = (executable, args) => spawnSync(executable, args, { stdio: "inherit" }).status;
assert.equal(run("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", sourcePath, "-o", binary]), 0);
assert.equal(run(binary, []), 0);
console.log("Rust, full-matrix reference, and jsdiff matched", checks.length, "vectors. The 4-million-cell work limit and step budget passed.");
