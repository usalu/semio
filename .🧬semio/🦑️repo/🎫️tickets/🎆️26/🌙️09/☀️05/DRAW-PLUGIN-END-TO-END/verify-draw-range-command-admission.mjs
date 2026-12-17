/** 🧪 Cross-check command shape with Ajv and full actor authority with SQLite. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { encodePackValue, decodePackValue, packValueToExactJson } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
const fixture=await Bun.file(new URL("./draw-range-command-admission-cases.json",import.meta.url)).json();
const manifest=await Bun.file(".cache/drcmd/stage.json").json();
const path=Object.keys(manifest.bases).find((path)=>path.endsWith(".json"));
const codecSchema=await Bun.file(".cache/drcmd/tree/"+path).json();
const base=".cache/drtx/tree/🧰️framework/🔨️modules/🖱️ui/🎬️action/🌳️tree-range/🧬️schema/🔣️.json";
const ajv=new Ajv({strict:true});
ajv.addSchema(await Bun.file(base).json(),"urn:semio:ui:tree-range");
const validate=ajv.compile(codecSchema);
const db=new Database(":memory:");
const sc=db.query("select json_extract(?1,'$.request.scope.activation') = ?3 and json_extract(?1,'$.request.scope.documentRevision') = json_extract(?1,'$.authority.documentRevision') and not exists(select 1 from json_each(?2) e where e.value is not json_extract(?1,'$.authority.' || e.key)) as allowed");
for(const row of fixture.cases){
 const input=packValueToExactJson(decodePackValue(encodePackValue(row.arguments)));
 assert.deepEqual(input,row.arguments,row.name);
 assert.equal(validate(input),row.schema,row.name+" schema");
 const {allowed}=sc.get(JSON.stringify(input),JSON.stringify(fixture.authority),fixture.activation);
 assert.equal(row.schema&&Boolean(allowed),row.allowed,row.name+" authority");
}
db.close();
console.log(fixture.cases.length+" canonical Pack round trips matched Ajv and SQLite authority checks");
