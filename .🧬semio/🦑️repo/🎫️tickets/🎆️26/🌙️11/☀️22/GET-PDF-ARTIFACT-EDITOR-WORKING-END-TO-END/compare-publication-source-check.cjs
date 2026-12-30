const { readFileSync, writeFileSync } = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const { DatabaseSync } = require("node:sqlite");
const Ajv2020 = require("ajv/dist/2020");
const read = name => readFileSync(path.join(__dirname, name), "utf8");
const fixture = JSON.parse(read("compare-publication-fixtures.json"));
const validate = new Ajv2020({strict: true}).compile(JSON.parse(read("compare-publication-fixture.schema.json")));
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const malformed = structuredClone(fixture);
malformed[0].offered.source.revision.pop();
assert.equal(validate(malformed), false);
malformed[0] = structuredClone(fixture[0]);
malformed[0].offered.source.revision[5] = 256;
assert.equal(validate(malformed), false);
const db = new DatabaseSync(":memory:");
const matcher = db.prepare("SELECT coalesce(? = ? AND ? = ? COLLATE BINARY AND ? = ?, 0) AS ok");
for (const row of fixture) {
  const {source} = row.offered;
  const live = row.live;
  const {ok} = matcher.get(source.instance, live?.instance ?? null, source.document, live?.document ?? null, Uint8Array.from(source.revision), live ? Uint8Array.from(live.revision) : null);
  assert.equal(Boolean(ok), row.accept, row.name);
}
const rust = value => 'CompareSource { instance: ' + value.instance + ', document: r###"' + value.document + '"###, revision: [' + value.revision.toString() + '] }';
const runtime = [
read("compare-publication-source.rs"),
"fn main() {",
...fixture.map(row => 'assert_eq!(' + rust(row.offered.source) + '.admits(' + (row.live ? "Some(" + rust(row.live) + ")" : "None") + '), ' + row.accept + ');'),
"}",
].join("\n");
const output = path.join(__dirname, "🗑️generated");
const source = path.join(output, "compare-publication-source-check.rs");
const binary = path.join(output, process.platform === "win32" ? "compare-publication-source-check.exe" : "compare-publication-source-check");
writeFileSync(source, runtime);
const run = (exe,args) => spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",source,"-o",binary]),0);
assert.equal(run(binary,[]),0);
console.log("Rust and SQLite matched", fixture.length, "revision admissions. Ajv refused incomplete and invalid revision arrays.");
