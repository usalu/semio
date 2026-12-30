const { spawnSync } = require("node:child_process");
const { mkdtempSync, readFileSync, rmSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");

const [receiptsPath, archivePath, option] = process.argv.slice(2);
if (!archivePath || (option && option !== "--check")) throw new Error("Provide live receipt and archive hydration source paths [--check]");

function between(path, start, end) {
  const input = readFileSync(path, "utf8");
  const first = input.indexOf(start), last = input.indexOf(end, first + start.length);
  if (first < 0 || last < 0 || first !== input.lastIndexOf(start)) throw new Error("Live receipt anchor changed in " + path);
  return input.slice(first, last);
}
const receipts = between(receiptsPath, "pub fn original_lifecycle_net_after", "\nfn phase_loan_refusal");
const hydrate = between(archivePath, "                            let before = cx.retained_progress();\n                            parent.advance(inline, cx)?;", "\n                        }");
const fixture = JSON.parse(readFileSync(join(__dirname, "hydrate-receipt-vectors.json"), "utf8"));

function vector(values) {
  if (values.length !== 4 || values.some(value => !Number.isSafeInteger(value) || value < 0)) throw new Error("Invalid receipt vector");
  return "receipt([" + values.join(",") + "])";
}
const cases = fixture.cases.map(item => {
  const expected = item.expected === null ? "None" : "Some(" + vector(item.expected) + ")";
  return "assert_eq!(original_lifecycle_delta(" + vector(item.before) + "," + vector(item.after) + ").ok()," + expected + ");";
});
for (const item of fixture.compositionCases) {
  if (!["subtract-reserved", "already-posted"].includes(item.oldFailure)) throw new Error("Unknown old receipt failure");
  cases.push("assert_composed(" + [item.before, item.after, item.child, item.reserved].map(vector).join(",") + "," + JSON.stringify(item.oldFailure) + ");");
}
const stub = readFileSync(join(__dirname, "hydrate-receipt-native-model.rs.in"), "utf8");
const program = stub.replace("RECEIPT_FUNCTIONS", () => receipts)
  .replace("HYDRATE_STATEMENTS", () => hydrate)
  .replace("PORTABLE_CASES", () => cases.join("\n"));
if (option === "--check") {
  console.log(cases.length + " ready live-source fixture cases");
  process.exit(0);
}
const work = mkdtempSync(join(__dirname, "🗑️generated", "hydrate-native-"));
try {
  const source = join(work, "receipt.rs");
  const binary = join(work, process.platform === "win32" ? "receipt.exe" : "receipt");
  writeFileSync(source, program);
  for (const [command, args] of [
    ["rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", source, "-o", binary]],
    [binary, []],
  ]) {
    const result = spawnSync(command, args, { stdio: "inherit" });
    if (result.status !== 0) throw result.error ?? new Error(command + " exited " + (result.signal ?? result.status));
  }
  console.log(cases.length + " live Rust receipt cases passed");
} finally {
  rmSync(work, { recursive: true, force: true });
}
