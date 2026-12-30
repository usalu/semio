const {spawnSync} = require("node:child_process");
const {mkdtempSync, readFileSync, rmSync, writeFileSync} = require("node:fs");
const {join} = require("node:path");

const [sourcePath, fixturePath, option] = process.argv.slice(2);
if (!sourcePath || !fixturePath || (option && option !== "--check")) throw Error("Provide live search source and fixtures [--check]");
const live = readFileSync(sourcePath, "utf8");
const start = live.indexOf("\n/// 🎯️ One occurrence:");
const end = live.indexOf("\n/// 🔎 Hits of");
if (start < 0 || end <= start || !live.slice(start, end).includes("pub fn replaced_text(")) throw Error("Search source anchors changed");

const {replacements} = JSON.parse(readFileSync(fixturePath, "utf8"), (key, value, context) =>
  key === "only" && typeof value === "number" ? BigInt(context.source) : value
);
function literal(value) {
  if (typeof value !== "string" || value.includes('\0') || value.includes('"####')) throw Error("Unsupported witness string");
  return 'r####"' + value + '"####';
}
const calls = replacements.map(({text, query, replacement, matchCase, only, result}, index) => {
  if (only !== null && (typeof only !== "bigint" || only < 0 || only > 2n ** 64n - 1n)) throw Error("Offset is not a u64");
  if (typeof matchCase !== "boolean") throw Error("Missing match case flag");
  const offset = only === null ? "None" : "Some(" + only + "u64 as usize)";
  const expected = result === null ? "None" : "Some(" + literal(result) + ")";
  const args = [literal(text), literal(query), literal(replacement), matchCase, offset];
  return "assert_eq!(replaced_text(" + args.join(", ") + ").as_deref(), " + expected + ', "vector ' + (index + 1) + '");';
});
const source = live.slice(start, end) + "\nfn main() {\n" + calls.join("\n") + "\n}\n";
if (option === "--check") {
  console.log("Prepared " + calls.length + " exact Rust calls, including both platform maxima");
  process.exit(0);
}
const work = mkdtempSync(join(__dirname, "🗑️generated", "replacement-native-"));
try {
  const path = join(work, "search.rs");
  const executable = join(work, process.platform === "win32" ? "search.exe" : "search");
  writeFileSync(path, source);
  for (const [command, options] of [
    ["rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "-C", "overflow-checks=yes", path, "-o", executable]],
    [executable, []],
  ]) {
    const result = spawnSync(command, options, {stdio:"inherit"});
    if (result.status !== 0) throw result.error ?? Error(command + " exited " + (result.signal ?? result.status));
  }
  console.log("Exact Rust replacement source passed " + calls.length + " fixtures with overflow checks enabled");
} finally {
  rmSync(work, {recursive:true, force:true});
}
