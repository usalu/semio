import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import Ajv from "ajv";
const d=dirname(fileURLToPath(import.meta.url));
const read=(p:string)=>readFileSync(resolve(d,p),"utf8");
const fixture=JSON.parse(read("central-air-browser-interchange.fixture.json"));
assert(new Ajv({strict:true}).validate(JSON.parse(read("central-air-browser-interchange.schema.json")),fixture));
assert.equal(new Set(fixture.cases.map((r:any)=>r.id)).size,fixture.cases.length);
const root=resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any");
const src=(p:string)=>readFileSync(resolve(root,p),"utf8");
const transfer=src("✏️editor/🔀️file-transfer/🦀️.rs"),natural=src("✏️editor/📄️natural-file/🦀️.rs");
const guard=transfer.indexOf("if matches!(format, \"idf\" | \"epjson\") && (!model.air_loops.is_empty() || !model.air_system_designs.is_empty())");
assert(guard>0 && guard<transfer.indexOf("let download = match format",guard));
assert(natural.includes("LocalizedLabel::native(CENTRAL_AIR_EXPORT_EN, CENTRAL_AIR_EXPORT_DE)"));
for(const r of fixture.cases.filter((v:any)=>v.phase==="current" && v.operation==="export")){
 const constant=transfer.match(new RegExp(`CENTRAL_AIR_EXPORT_${r.locale.toUpperCase()}: &str = \"([^\"]+)\"`));
 assert(constant);assert.equal(constant[1].replace("{format}",r.format),r.message);assert(transfer.includes(r.code));
}
const audit=src("🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🔎️audit/🦀️.rs");
const current=fixture.cases.find((r:any)=>r.id==="current-lossy-import");assert(audit.includes(current.code)&&audit.includes(current.message));
const patch=read("central-air-native-assembly.patch");
for(const id of ["draft-supported-import","draft-unsupported-import"]){const r=fixture.cases.find((v:any)=>v.id===id);assert(patch.includes(r.code)&&patch.includes(r.message));}
assert(natural.includes("energy.import.report"));
console.log(`PASS ${fixture.cases.length} acceptance vectors, bilingual refusal wiring and detached import notice anchors`);
