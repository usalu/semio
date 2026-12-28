import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
const read = name => JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
const fixture=read("🧫️brep-glb-transfer.json");
assert.ok(new Ajv().validate(read("🧬️brep-glb-transfer.schema.json"),fixture));
for(const row of fixture.cases){
 const original=Buffer.from(fixture.sourceHex,"hex"), copy=Buffer.alloc(row.capacity>=original.length?original.length:0);
 const count=Math.min(row.steps,copy.length);for(let i=0;i<count;i++)copy[i]=original[i];
 const ready=!row.cancel&&count===original.length;
 assert.equal(ready,row.transferred,row.id);
 assert.equal(original.toString("hex"),fixture.sourceHex);
 if(ready)assert.equal(copy.toString("base64"),"Z2xURgIAAAAMAAAA");
}
console.log("Ajv/Node reference: denied, partial, cancelled and exact owned byte transfer passed");
