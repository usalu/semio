import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { strict as assert } from "node:assert";
const require=createRequire(process.cwd()+"/package.json");const { Validator }=require("jsonschema");const { vec2 }=require("gl-matrix");
const base="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const fixture=JSON.parse(readFileSync(base+"✏️editor/🧪️tests/🔬️unit/🔌️in-port-and-lane-verbs/🧫️fixtures/🧩️add-node-native.json"));
const schema=JSON.parse(readFileSync(base+"🧬️schema/🔣️.json"));const validator=new Validator();validator.addSchema(schema,schema.$id);
for (const [value,name] of [[fixture.document.kindCatalogs.parts[0],"Puzzle5dCatalogPartKind"],[fixture.expected.grip,"Puzzle5dGrip"]]) {
 const result=validator.validate(value,{$ref:schema.$id+"#/$defs/"+name});assert.ok(result.valid,result.errors.map(String).join("; "));
}
const kind=fixture.document.kindCatalogs.parts[0], template=kind.grips[0], expected=fixture.expected.grip;
assert.equal(kind.representations.find(row=>row.url.trim())?.url,fixture.expected.meshUrl);
assert.equal(expected.id,template.id);assert.equal(expected.gripKind,template.gripKind);
assert.equal(expected["2d"].angle,template.angle2d);assert.equal(expected["2d"].radius,template.radius2d);
assert.equal(expected["3d"].radius,template.radius);assert.notEqual(template.radius2d,template.radius);assert.notEqual(template.t,template.angle2d);
assert.deepEqual(expected["3d"].position,template.point);assert.deepEqual(expected["3d"].direction,template.direction);
const point=vec2.scale(vec2.create(),vec2.fromValues(Math.cos(template.angle2d),Math.sin(template.angle2d)),template.radius2d);
assert.ok(Math.abs(point[0]-3.875649686842579)<1e-6 && Math.abs(point[1]-0.9896158370180917)<1e-6);
console.log("Native catalog schema and independent mesh/grip reference projection passed; no mounted command executed");
