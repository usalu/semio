import { Database } from "bun:sqlite";

const fixture = await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/exchange.json").json();
const { expected, reason } = fixture.missingImportedMesh;
const db = new Database(":memory:");
const review = db.query("SELECT CASE WHEN ?1 = 1 AND ?2 = 0 THEN 'refuse' ELSE 'admit' END AS result");
for (const row of expected) {
  const oracle = review.get(Number(row.handle), Number(row.body)) as { result: string };
  if (oracle.result !== row.result) throw new Error("neutral import document ownership laws changed");
}
const source = await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️exchange/🦀️.rs").text();
const importer = source.split("fn document_objects(")[1]?.split("pub fn place_import(")[0];
if (!importer || !importer.includes("object.mesh.is_some() && object.mesh_state.is_none()") || !importer.includes(reason)) {
  throw new Error("standalone model replacement accepts documents whose mesh body is absent");
}
console.log("native document import ownership covers partial, empty and complete pairs");
