import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Validator } from "jsonschema";

const read=path=>JSON.parse(readFileSync(path,"utf8"));
const contract=read("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/🔀️projection/🧪️tests/🔣️.json");
const fixture=read("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧬️schema/../🧪️tests/🔣️catalog-geometry.json");
const schema=read("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧬️schema/🔣️.json");
const shape=new Validator();
const unique=rows=>new Set(rows.map(row=>row.id)).size===rows.length;
function project(wire,cancelled) {
    if(cancelled)return{status:"cancelled"};
    assert.ok(shape.validate(wire,schema).valid);
    if(!unique(wire.representations))return{status:"duplicate-representation-id"};
    const types=new Set(wire.gripKinds.map(row=>row.id));
    if(wire.grips.some(row=>!types.has(row.gripKind)))return{status:"unresolved-grip-kind"};
    const signed=word=>{
        const bytes=Uint8Array.from(Buffer.from(word.bits,"hex"));
        return new DataView(bytes.buffer).getFloat64(0);
    };
    return{status:"ready",representations:wire.representations.map(row=>({...row,url:row.url??""})),signedWidth:signed(wire.presentation2d.width)};
}
for(const row of contract.cases) {
    const wire=structuredClone(fixture.wire);
    if(row.name==="duplicateRepresentation")wire.representations[1].id=wire.representations[0].id;
    if(row.name==="missingGripKind")wire.grips[0].gripKind="missing";
    const projected=project(wire,row.cancelAfter!==undefined || row.cancelWhenRows===true);
    assert.equal(projected.status,row.expected,row.name);
    if(projected.status!=="ready") {assert.equal(projected.representations,undefined); continue;}
    assert.deepEqual(projected.representations.map(row=>row.id),["reference","capsule-shell"]);
    assert.equal(projected.representations[0].url,"");
    assert.equal(projected.representations[1].url,"/mesh/🧊️capsule_J.glb");
    assert.deepEqual(projected.representations[1].tags,["detail","müller"]);
    assert.ok(Object.is(projected.signedWidth,-0));
}
console.log("Puzzle geometry reference preserved ordered representations and signed zero, and withheld invalid or cancelled catalogs");
