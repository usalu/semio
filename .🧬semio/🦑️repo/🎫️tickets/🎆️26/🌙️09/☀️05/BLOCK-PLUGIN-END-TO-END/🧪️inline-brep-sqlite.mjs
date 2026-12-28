import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { globSync } from "glob";

const fixture = JSON.parse(readFileSync(new URL("./🔣️inline-brep-value.fixture.json", import.meta.url), "utf8"));
const source = fixture.source;
const paths = globSync("✏️s/🔌️plugins/🧱️block/🗿️artifacts/{🧊️3d,🖐️5d}/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql");
assert.equal(paths.length, 2);
for (const path of paths) {
  const dimension = path.includes("🧊️3d") ? 3 : 5;
  const table = `block${dimension}_representation`;
  const old = `CREATE TABLE ${table} (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES block${dimension}_document(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, name TEXT NOT NULL, mesh_url TEXT, lod TEXT, description TEXT NOT NULL);`;
  const columns = "source_schema TEXT, source_id TEXT, source_unit TEXT, source_frame TEXT, source_pack_base64 TEXT";
  const check = "CHECK ((source_schema IS NULL AND source_id IS NULL AND source_unit IS NULL AND source_frame IS NULL AND source_pack_base64 IS NULL) OR (source_schema IS NOT NULL AND source_id IS NOT NULL AND source_unit IS NOT NULL AND source_frame IS NOT NULL AND source_pack_base64 IS NOT NULL))";
  const sql = readFileSync(path, "utf8");
  assert.equal(sql.split(old).length, 2);
  const db = new Database(":memory:");
  db.exec(sql.replace(old, old.slice(0, -2) + `, ${columns}, ${check});`));
  db.run(`INSERT INTO block${dimension}_document (id, schema) VALUES (1, 'fixture')`);
  const put = db.prepare(`INSERT INTO ${table} (document_id, ordinal, native_id, name, description, source_schema, source_id, source_unit, source_frame, source_pack_base64) VALUES (1, 0, ?, '', '', ?, ?, ?, ?, ?)`);
  const get = db.prepare(`SELECT native_id, source_schema, source_id, source_unit, source_frame, source_pack_base64 FROM ${table} WHERE native_id = ?`);
  const del = db.prepare(`DELETE FROM ${table} WHERE native_id = ?`);
  const args = [fixture.representationId, source.schema, source.sourceId, source.unit, source.frame, source.packBase64];
  put.run(...args);
  const original = get.get(args[0]);
  assert.deepEqual(Object.values(original), args);
  del.run(args[0]);
  assert.equal(get.get(args[0]), null);
  put.run(...Object.values(original));
  assert.deepEqual(get.get(args[0]), original);
  assert.deepEqual([...Buffer.from(original.source_pack_base64, "base64")], fixture.expectedBytes);
  assert.throws(() => put.run("partial", source.schema, null, source.unit, source.frame, source.packBase64));
  put.run("none", null, null, null, null, null);
  db.close();
}
console.log("Both adapted Block SQLite schemas preserve source across delete and redo (opaque fixture)");
