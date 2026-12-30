const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const [mode, source, python] = process.argv.slice(2);
let method = fs.readFileSync(source, "utf8");
if (mode === "--mounted") {
  const offset = method.indexOf("    pub fn try_from_slice_controlled(");
  const end = method.indexOf("\n    /// 📐", offset);
  assert(offset >= 0 && end > offset);
  method = method.slice(offset, end);
}
const temp = path.join(__dirname, "🗑️generated");
fs.mkdirSync(temp, { recursive: true });
const code = fs.readFileSync(path.join(__dirname, "pdf-sqlite-paged-reconstruct-fixture.rs"), "utf8").replace("__METHOD__", () => method);
const file = path.join(temp, "pdf-sqlite-paged-reconstruct.rs");
const binary = path.join(temp, "pdf-sqlite-paged-reconstruct");
fs.writeFileSync(file, code);
function invoke(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw Error(result.error?.message ?? result.stderr);
  return result.stdout.trim();
}
invoke("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--crate-name", "pdf_sqlite_paged_reconstruct", "-Awarnings", file, "-o", binary]);
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-sqlite-paged-reconstruct-cases.json"), "utf8"));
const sql = "import json,sqlite3,sys; db=sqlite3.connect(':memory:'); print(json.dumps([db.execute('with s as (select ? bytes, ? allow, ? cancel), p as (select *,min((allow/4112),((bytes+4095)/4096),((cancel+4095)/4096)) pages from s), q as (select *,min(bytes,4096*pages) placed from p) select case when bytes>786469 then \\'extent\\' when placed>=cancel then \\'cancel\\' when placed=bytes then \\'success\\' else \\'limit\\' end, case when bytes>786469 then 0 else pages*4112 end, case when bytes>786469 then 0 else placed end, case when bytes>786469 then 0 else min(placed,4096) end, bytes<=786469 from q', c).fetchone() for c in json.loads(sys.argv[1])]))";
const independent = JSON.parse(invoke(python, ["-c", sql, JSON.stringify(cases)]));
const results = invoke(binary, cases.flat().map(String)).split("\n").map(line => line.split(" "));
assert.equal(results.length, cases.length);
for (const [index, result] of results.entries()) {
  assert.deepEqual([result[0], ...result.slice(1).map(Number)], independent[index], JSON.stringify({case:cases[index], result}));
}
console.log("Paged reconstruction method and SQLite ledger passed", cases.length, "cases");
