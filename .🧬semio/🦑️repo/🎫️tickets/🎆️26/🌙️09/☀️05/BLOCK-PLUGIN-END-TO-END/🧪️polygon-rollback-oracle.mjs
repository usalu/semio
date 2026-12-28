import assert from "node:assert/strict";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const dir=dirname(fileURLToPath(import.meta.url));
const fixture=JSON.parse(readFileSync(join(dir,"🧫️brep-edge-reservations.json"),"utf8"));
assert.ok(new Ajv().validate(JSON.parse(readFileSync(join(dir,"🧬️brep-edge-reservations.schema.json"),"utf8")),fixture));
const preexisting=fixture.assembly.firstRingEdgeLabels.slice();
const owned=fixture.rollbackOrder.slice().reverse();
let live=preexisting.slice(),released=[],closed=false;
const cancel=(grant)=>{if(!grant||closed)return false;const entry=owned.pop();if(entry){released.push(entry);return true}closed=true;return true};
assert.equal(cancel(false),false);assert.equal(owned.length,5);assert.deepEqual(live,preexisting);
while(!closed){assert.ok(cancel(true));assert.deepEqual(live,preexisting)}
assert.deepEqual(released,fixture.rollbackOrder);assert.equal(cancel(true),false);
console.log("Ajv rollback model: denied funding preserves owners; journal releases in reverse while original edges remain");
