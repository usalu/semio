const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const [source, python] = process.argv.slice(2);
const input = fs.readFileSync(source, "utf8");
const extract = (start, end) => {
  const offset = input.indexOf(start);
  const boundary = input.indexOf(end, offset);
  assert(offset >= 0 && boundary > offset, start);
  return input.slice(offset, boundary);
};
const fixture = path.join(__dirname, "pdf-attachment-pair-grant-fixture.rs");
const generated = path.join(__dirname, "🗑️generated");
const testSource = path.join(generated, "pdf-attachment-pair-grant.rs");
const test = path.join(generated, "pdf-attachment-pair-grant");
fs.mkdirSync(generated, { recursive: true });
const code = fs.readFileSync(fixture, "utf8")
  .replace("__LISTED_ATTACHMENT__", extract("    fn listed_attachment(", "    fn catalog_dests("))
  .replace("__REACHABILITY__", extract("fn attachment_lift_extent(", "/// 📥️ Pushes one item"))
  .replace("__GRANTS__", extract("fn quote(event: Event)", "fn tree_turn("));
fs.writeFileSync(testSource, code);
function invoke(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8" });
  if (result.status !== 0) throw Error(result.error?.message ?? result.stderr);
  return result.stdout.trim();
}
invoke("rustup", ["run", "nightly-2026-07-20", "rustc", "--crate-name", "pdf_attachment_pair_grant", "-Awarnings", testSource, "-o", test]);
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "pdf-attachment-pair-grant-cases.json"), "utf8"));
const sql = "import json,sqlite3,sys; cases=json.loads(sys.argv[1]); db=sqlite3.connect(':memory:'); print(json.dumps([db.execute(\"select case when mode='unsupported' then 'deferred' when mode='empty' then 'more' when grant < 7 or body*4 > grant then 'needs' else 'more' end, case when mode='pair' and grant >= 7 and body*4 <= grant then 1 else 0 end, case when mode='empty' then 0 else 1 end from (select ? body, ? grant, ? mode)\", c).fetchone() for c in cases]))";
const independent = JSON.parse(invoke(python, ["-c", sql, JSON.stringify(cases)]));
const results = invoke(test, cases.flat().map(String)).split("\n").map(line => line.split(" "));
assert.equal(results.length, cases.length);
for (const [index, result] of results.entries()) {
  const [event, quoted, work, allocated, released, pair, frames, lifted, clones] = [result[0], ...result.slice(1).map(Number)];
  const [expected, advanced, expectedFrames] = independent[index];
  assert.deepEqual([event, pair, frames, lifted, clones, released], [expected, advanced, expectedFrames, advanced, advanced * 2, 0], JSON.stringify({case:cases[index], result}));
  if (event === "needs") {
    assert.equal(work, 0);
    assert.equal(allocated, 0);
    assert(quoted > cases[index][1]);
    if (cases[index][1] >= 7) assert(quoted >= cases[index][0] * 4);
  } else if (lifted) assert(allocated <= cases[index][1] && work === 1);
}
console.log("Exact controlled attachment method and SQLite oracle passed", results.length, "cases");