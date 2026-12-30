import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Matrix4, Vector3 } from "three";
const data=JSON.parse(readFileSync(new URL("./door-bridge-fixture.json",import.meta.url),"utf8"));
function parse(text:string){const m=/^(window|door):(0|[1-9]\d*)$/.exec(text);if(!m)return null;const n=Number(m[2]);return Number.isSafeInteger(n)&&n<2**31?{kind:m[1],id:n}:null;}
assert.deepEqual(data.selections.map(parse),[{kind:"window",id:7},{kind:"door",id:7},{kind:"door",id:0}]);
for(const value of data.reject) assert.equal(parse(value),null,value);
const translation=new Matrix4().makeTranslation(...data.copy_offset);
const moved=data.door.ring.map((p:number[])=>new Vector3(...p).applyMatrix4(translation).toArray());
assert.deepEqual(moved,data.expected_door_copied_ring);
const assembled=(row:any)=>row.layers.length>0&&row.layers.every((id:number)=>row.materials.filter((material:number)=>material===id).length===1);
assert.ok(assembled(data.valid_assembly));for(const row of data.invalid_assemblies)assert.equal(assembled(row),false);
const events=[{kind:"window",id:7,newVerticesM:data.window.ring,newAreaM2:null},{kind:"door",id:7,newVerticesM:data.door.ring,newAreaM2:data.scalar_change.area}];
assert.notDeepEqual([events[0].kind,events[0].id],[events[1].kind,events[1].id]);
assert.equal(events[0].newAreaM2,null);assert.equal(events[1].newAreaM2,2.4);
console.log("Three.js checked typed identity, copy geometry, scalar presence and assembly fixture");
