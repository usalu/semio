import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import {parsePatch,applyPatch} from "diff";
const dir=new URL("./",import.meta.url),fixture=JSON.parse(readFileSync(new URL("🧫️brep-binding-event.json",dir),"utf8"));
const pack=readFileSync(fixture.sourcePack.path);assert.equal(createHash("sha256").update(pack).digest("hex"),fixture.sourcePack.sha256);
const patches=parsePatch(readFileSync(new URL("🗑️generated/brep-sqlite-codecs-fragment.patch",dir),"utf8"));
const patched=path=>{const p=patches.find(x=>x.newFileName===path);assert.ok(p,`missing patch ${path}`);const text=applyPatch(readFileSync(path,"utf8"),p);assert.notEqual(text,false);return text};
for(const [dim,n] of [["🧊️3d",3],["🖐️5d",5]]){
 const root=`✏️s/🔌️plugins/🧱️block/🗿️artifacts/${dim}/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot`,sql=patched(`${root}/🗄️.sql`),ts=patched(`${root}/🗄️schema/🟦️.ts`);
 assert.equal(ts.split("`")[1].trim(),sql.trim());
 const db=new Database(":memory:");db.exec(sql);db.run(`INSERT INTO block${n}_document (id,schema) VALUES (1,'fixture')`);
 const table=`block${n}_representation`,put=db.prepare(`INSERT INTO ${table} (document_id,ordinal,native_id,name,description,source_schema,source_id,source_unit,source_frame,source_pack_base64) VALUES (1,0,?,'','',?,?,?,?,?)`);
 const args=[fixture.representationId,"s.stdio.semio@v1/brep",fixture.sourceId,fixture.unit,fixture.frame,pack.toString("base64")];put.run(...args);
 const read=()=>db.query(`SELECT native_id,source_schema,source_id,source_unit,source_frame,source_pack_base64 FROM ${table} WHERE native_id=?`).get(args[0]);
 const original=read();assert.deepEqual(Object.values(original),args);db.run(`DELETE FROM ${table} WHERE native_id=?`,[args[0]]);assert.equal(read(),null);put.run(...args);
 assert.throws(()=>put.run("partial",args[1],null,args[3],args[4],args[5]));put.run("no-source",null,null,null,null,null);
 const saved=db.serialize();db.close();const reopen=Database.deserialize(saved),after=reopen.query(`SELECT source_pack_base64 FROM ${table} WHERE native_id=?`).get(args[0]);assert.deepEqual(Buffer.from(after.source_pack_base64,"base64"),pack);reopen.close();
}
console.log("SQLite engine: staged 3D/5D physical schemas match TS schemas and preserve real Pack bytes across delete/redo/reopen; partial source refused");
