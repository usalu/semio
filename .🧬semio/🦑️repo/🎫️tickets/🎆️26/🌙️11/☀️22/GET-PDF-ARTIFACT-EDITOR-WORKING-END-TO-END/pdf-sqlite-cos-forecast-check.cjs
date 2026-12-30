const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const [cosPath, projectionPath, python] = process.argv.slice(2);
const [cos, projection] = [cosPath, projectionPath].map(file => fs.readFileSync(file, "utf8"));
function extract(text, start, end) {
  const offset = text.indexOf(start);
  const boundary = end ? text.indexOf(end, offset) : text.length;
  assert(offset >= 0 && boundary > offset, start);
  return text.slice(offset, boundary);
}
const temp = path.join(__dirname, "🗑️generated");
fs.mkdirSync(temp, { recursive: true });
const code = fs.readFileSync(path.join(__dirname, "pdf-sqlite-cos-forecast-fixture.rs"), "utf8")
  .replace("__INSERT_METHODS__", extract(projection, "    pub fn insert(&mut self,", "    pub fn insert_key("))
  .replace("__FORECAST__", extract(projection, "fn forecast_row("))
  .replace("__WRITE_SHALLOW__", extract(cos, "fn write_shallow(", "pub fn read_dictionary("));
const file = path.join(temp, "pdf-sqlite-cos-forecast.rs");
const binary = path.join(temp, "pdf-sqlite-cos-forecast");
fs.writeFileSync(file, code);
function invoke(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw Error(result.error?.message ?? result.stderr);
  return result.stdout.trim();
}
invoke("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2021", "--crate-name", "pdf_sqlite_cos_forecast", "-Awarnings", file, "-o", binary]);
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-sqlite-cos-forecast-cases.json"), "utf8"));
const results = invoke(binary, cases.flat().map(String)).split("\n").map(line => line.split(" "));
const sql = "import json,sqlite3,sys; db=sqlite3.connect(':memory:'); print(json.dumps([db.execute(\"select length(zeroblob(8))+length(zeroblob(8))+length('stream')+length(zeroblob(8))+length(zeroblob(?))\",(case[0],)).fetchone()[0] for case in json.loads(sys.argv[1])]))";
const rowTotals = JSON.parse(invoke(python, ["-c", sql, JSON.stringify(cases)]));
assert.equal(results.length, cases.length);
assert.equal(rowTotals.length, cases.length);
for (const [index, result] of results.entries()) {
  const [size, limit, mode] = cases[index];
  const [ok, bytes, detail, flattens] = [result[0] === "true", ...result.slice(1).map(Number)];
  if (mode === "forecast") {
    const total = rowTotals[index];
    const valid = limit >= total;
    assert.deepEqual([ok, bytes, detail, flattens], [valid, valid ? total : 8, valid ? 2 : 1, 0], JSON.stringify({case:cases[index], result}));
  } else {
    let checksum = 0;
    for (let offset = 0; offset < size; offset++) checksum += (offset * 31 + 17) & 255;
    assert.deepEqual([ok, bytes, detail, flattens], [true,size,checksum,size>4096 ? 1 : 0], JSON.stringify({case:cases[index], result}));
  }
}
console.log("Exact PDF SQLite forecast and independent SQLite/JavaScript oracle passed", cases.length, "cases");
