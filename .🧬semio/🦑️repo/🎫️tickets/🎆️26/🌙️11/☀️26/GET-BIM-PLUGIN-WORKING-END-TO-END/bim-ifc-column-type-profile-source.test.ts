import { test, expect } from "bun:test";
import Parser from "web-tree-sitter";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Database } from "bun:sqlite";
const root=import.meta.dirname, stage=join(root,"🗑️generated","bim-ifc-column-type-profile-stage");
const hash=(v:Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(stage,"review.json"));
assert.equal(hash(bytes),"5696d0f186e5726fbc14a522fde0a873f97349d54c9a773670aeead2d7254c8f");
const review=JSON.parse(bytes.toString());
assert.equal(review.baseReviewSha256,"c072277ebc81f77560939e63088e1024cf9f6236e7e16901b2b412e97caa6f67");
const row=review.changes[0],sourceBytes=await readFile(join(stage,row.after));
assert.equal(hash(sourceBytes),row.after);
assert.equal(row.before,"c07cbf5e9672c7da159647df50fc7b89c7229716c899d8502efd67e5b311a3c1");
const source=sourceBytes.toString(),column=source.split("fn column(i:")[1]!.split("fn beam(i:")[0]!;
assert.ok(column.indexOf("profile-holes-unsupported") < column.indexOf("profile_of(&body.section)"));
assert.ok(column.includes("from_json_str::<Column>"));
assert.ok(column.includes("existing.profile == profile"));
assert.ok(column.includes("if implicit_rectangle || empty_custom"));
assert.ok(column.includes("ColumnType { profile: profile.clone(), ..existing }"));
assert.ok(column.includes("**kind == adjusted"));
const vectors=JSON.parse(await readFile(join(root,"bim-ifc-column-type-profile-vectors.json"),"utf8"));
const db=new Database(":memory:");
const query=db.query("SELECT CASE WHEN ?1 = ?2 THEN 'keep' WHEN (?1 = 'rectangle:0:0' AND ?3 = 0) OR ?1 = 'custom:empty' THEN 'reconcile' ELSE 'derive' END AS action");
for(const item of vectors.cases){
  const decision=item.existing===item.incoming?"keep":((item.existing==="rectangle:0:0"&&!item.authored)||item.existing==="custom:empty")?"reconcile":"derive";
  assert.equal(decision,item.expected,item.name);
  assert.equal((query.get(item.existing,item.incoming,Number(item.authored)) as {action:string}).action,item.expected,item.name);
}
db.close();
console.log("Pinned successor source and "+vectors.cases.length+" neutral vectors agree with SQLite");

test("the typed-column source successor parses as Rust", async () => {
  await Parser.init();
  const parser = new Parser();
  try {
    parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
    const tree = parser.parse(source);
    try { expect(tree?.rootNode.hasError()).toBe(false); }
    finally { tree?.delete(); }
  } finally { parser.delete(); }
});
