import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import Ajv from"ajv";

test("unavailable witness selection matches the independent admission table",()=>{const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🧪️tests/",rows=JSON.parse(readFileSync(base+"🧾️witness-coverage.json","utf8")),schema=JSON.parse(readFileSync(base+"🧾️witness-coverage.schema.json","utf8"));expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const r of rows){const result=db.query("select (?1 and not ?2 and (not ?3 or ?6 in ('cancelled','fault')) and not ?4 and not ?5 and ?6 != 'none') selected").get(Number(r.requested),Number(r.abandoned),Number(r.group),Number(r.committed),Number(r.owner),r.terminal) as{selected:number};expect(Boolean(result.selected)).toBe(r.fallback);}}finally{db.close();}});
