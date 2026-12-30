import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const planner = engine + "/🎯️targets/🧊️wgpu/🧲️shell-plugins/⏳️reload-deferral";
const cases = JSON.parse(await readFile(planner + "/🧪️cases.json", "utf8"));
const db = new Database(":memory:");
db.exec("CREATE TABLE edge(owner TEXT, member TEXT); CREATE TABLE selected(id TEXT); CREATE TABLE blocked(id TEXT);");
const closure = db.query([
  "WITH RECURSIVE",
  "vertices(id) AS (SELECT id FROM selected UNION SELECT id FROM blocked UNION SELECT owner FROM edge UNION SELECT member FROM edge),",
  "requires(owner, member) AS (SELECT id, id FROM vertices UNION SELECT r.owner, e.member FROM requires r JOIN edge e ON e.owner = r.member),",
  "linked(head, tail) AS (SELECT r.owner, r.member FROM requires r JOIN selected a ON a.id = r.owner JOIN selected b ON b.id = r.member",
  "UNION SELECT r.member, r.owner FROM requires r JOIN selected a ON a.id = r.owner JOIN selected b ON b.id = r.member),",
  "deferred(id) AS (SELECT r.member FROM requires r JOIN blocked b ON b.id = r.owner JOIN selected s ON s.id = r.member",
  "UNION SELECT links.tail FROM deferred d JOIN linked links ON links.head = d.id)",
  "SELECT s.id, EXISTS(SELECT 1 FROM deferred d WHERE d.id = s.id) AS deferred FROM selected s ORDER BY s.id",
].join(" "));
for (const row of cases) {
  db.exec("DELETE FROM edge; DELETE FROM selected; DELETE FROM blocked;");
  for (const [owner, edges] of row.edges) for (const edge of edges) db.run("INSERT INTO edge VALUES (?,?)", [owner, edge]);
  for (const selected of row.selected) db.run("INSERT INTO selected VALUES (?)", [selected]);
  for (const blocked of row.blocked) db.run("INSERT INTO blocked VALUES (?)", [blocked]);
  const actual = closure.all() as {id: string; deferred: number}[];
  assert.deepEqual(actual.filter(result => result.deferred).map(result => result.id), row.deferred, row.name);
  assert.deepEqual(actual.filter(result => !result.deferred).map(result => result.id), row.safe, row.name);
}
db.close();

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
for (const path of [
  planner + "/🦀️.rs",
  engine + "/🎯️targets/🧊️wgpu/🧲️shell-plugins/🦀️.rs",
]) {
  const tree = parser.parse(await readFile(path, "utf8"));
  assert(tree && !tree.rootNode.hasError(), path);
}
console.log("PASS eight shared WGPU reload cases against SQLite and the shared Rust planner parses");
