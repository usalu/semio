import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/";
const cases=JSON.parse(readFileSync(root+"🧫️archive-capture-states.json","utf8"));
const schema=JSON.parse(readFileSync(root+"🧫️archive-capture-states.schema.json","utf8"));

test("archive capture state laws match independent ordered SQLite checks",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 using db=new Database(":memory:");
 const match=db.query("select json_array_length(?1)>0 and not exists(select 1 from json_each(?1) where value='changed') and ?2='same' as accepted");
 for(const row of cases){const result=match.get(JSON.stringify(row.preflight),row.final) as {accepted:number};expect(Boolean(result.accepted),row.name).toBe(row.accepted);}
});
