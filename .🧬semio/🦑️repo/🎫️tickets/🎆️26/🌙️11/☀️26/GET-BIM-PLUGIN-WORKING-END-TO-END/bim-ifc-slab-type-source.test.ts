import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
const dir=join(import.meta.dirname,"🗑️generated","bim-ifc-slab-type-stage"),sha=(b:Uint8Array)=>Bun.SHA256.hash(b,"hex");
const bytes=await readFile(join(dir,"review.json"));assert.equal(sha(bytes),"c6dd86697b6dae9e3cf235c06451c5561811d19a86b82d6df8688eb0a0c364bd");
const review=JSON.parse(bytes.toString());assert.equal(review.baseReviewSha256,"05377a97f1ae3ca344395e8ad32383fb5e02136bf336f110202b82355632db2c");
const files=await Promise.all(review.changes.map(async (r:any)=>{const b=await readFile(join(dir,r.after));assert.equal(sha(b),r.after);return b.toString()}));
assert.equal(review.changes[0].before,"291cfcae53184c12cc225c3cf6a5cf05e26c3398cf03f015566bd04123cc4225");
assert.equal(review.changes[1].before,"6e0c4a38b859715bd0b927afc7dc7732596e58854d427bb42a45c90a28abb2dc");
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(resolve("node_modules","tree-sitter-wasms","out","tree-sitter-rust.wasm")));
for(const file of files){const tree=parser.parse(file);assert.ok(tree&&!tree.rootNode.hasError(),"Rust syntax");}
const [source,notes]=files,helper=source.split("fn layered_slab_type(")[1]!.split("fn slab_body_frame(")[0]!;
for(const token of ["if empty && type_ifc.is_some_and","(sum - thickness).abs() <= 1e-9","layer.thickness.is_finite()","sum.is_finite()","layer.thickness > 0.0","get_mut(&known).expect(\"known slab type\").layers = layers","let derived = SlabType { name, layers }","ifc-slab-type-derived"])assert.ok(helper.includes(token),token);
assert.ok(notes.includes("ifc-slab-type-derived"));assert.ok(source.includes("from_json_str::<Slab>"));
const vectors=JSON.parse(await readFile(join(import.meta.dirname,"bim-ifc-slab-type-vectors.json"),"utf8"));
const db=new Database(":memory:");db.run("CREATE TABLE layers (value REAL)");
const classify=db.query("SELECT CASE WHEN COUNT(*)=0 AND ?2=0 THEN 'fill' WHEN COUNT(*)>0 AND SUM(CASE WHEN value <= 0 THEN 1 ELSE 0 END)=0 AND ABS(SUM(value)) <= 1.7976931348623157e308 AND ABS(SUM(value)-?1) <= 1e-9 * MAX(ABS(SUM(value)), ABS(?1), 1.0) THEN 'reuse' ELSE 'derive' END AS action FROM layers");
for(const v of vectors.cases){db.run("DELETE FROM layers");for(const value of v.layers)db.query("INSERT INTO layers VALUES (?1)").run(value);assert.equal((classify.get(v.body,Number(v.associated)) as {action:string}).action,v.action,v.name)}
db.close();console.log("Pinned slab type sources, tree-sitter and "+vectors.cases.length+" SQLite decision vectors passed");
