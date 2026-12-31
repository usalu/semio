/** 📏 Compares exact Rust DXF dash registration with SQLite equality over the numeric pattern vectors. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const dir = import.meta.dir, generated = join(dir, "🗑️generated");
const [before] = process.argv.slice(2);
const vector = JSON.parse(readFileSync(join(dir, "bim-dxf-dashes.json"), "utf8"));
const fragment = before ? "bim-dxf-used-patterns-fragment-0828.json" : "bim-dxf-dash-identity-fragment-1613.json";
const [row] = JSON.parse(readFileSync(join(dir, fragment), "utf8"));
const source = readFileSync(join(generated, "sheet-objects", row.after), "utf8");
assert.equal(Bun.SHA256.hash(source, "hex"), row.after);
const start = source.indexOf(before ? "fn dash_name(" : "fn register_dash(");
const end = source.indexOf("\n}\n", start);
assert.ok(start >= 0 && end > start);
const helper = source.slice(start, end + 3);
using db = new Database(":memory:");
db.exec("create table pattern (segments text unique, id integer primary key)");
const put = db.query("insert into pattern (segments) values (?) on conflict do nothing");
const lookup = db.query("select id from pattern where segments = ?");
const names = vector.patterns.map(pattern => {
  const serialized = JSON.stringify(pattern);
  put.run(serialized);
  return "DASH_" + lookup.get(serialized).id;
});
assert.deepEqual(names, vector.names);
const float = value => Number.isInteger(value) ? value + ".0" : String(value);
const rows = vector.patterns.map(pattern => "[" + pattern.map(float).join(", ") + "]").map(row => before ? "dash_name(&" + row + ")" : "register_dash(&mut patterns, &" + row + ")");
const main = "use std::collections::BTreeMap;\n" + helper + "\nfn main(){"
  + (before ? "" : "let mut patterns = BTreeMap::new();")
  + "for name in [" + rows.join(",") + "] {println!(\"{}\", name);}}";
const scratch = mkdtempSync(join(generated, "dash-"));
try {
  const rust = join(scratch, "main.rs"), binary = join(scratch, process.platform === "win32" ? "dash.exe" : "dash");
  writeFileSync(rust, main);
  const compiled = Bun.spawnSync(["rustc","--edition=2024",rust,"-o",binary], { stderr:"inherit" });
  assert.equal(compiled.exitCode, 0);
  const exported = Bun.spawnSync([binary], { stderr:"inherit" });
  assert.equal(exported.exitCode, 0);
  assert.deepEqual(exported.stdout.toString().trim().split("\n"), names);
  console.log("DXF dash symbols distinguish close or long patterns and reuse identical patterns");
} finally {
  rmSync(scratch, { recursive:true, force:true });
}
