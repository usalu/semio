import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { strict as assert } from "node:assert";
const require=createRequire(process.cwd()+"/package.json");
const { Validator }=require("jsonschema");
const { vec2 }=require("gl-matrix");
const base="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/";
const fixture=JSON.parse(readFileSync(base+"🔨️modules/♻️rewriting/🧪️tests/🔣️grip-geometry.json"));
const schema=JSON.parse(readFileSync(base+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json"));
const validator=new Validator();validator.addSchema(schema,schema.$id);
for (const [value,name] of [[fixture.template,"Puzzle5dGripTemplate"],[fixture.expected,"Puzzle5dGrip"]]) {
  const result=validator.validate(value,{$ref:schema.$id+"#/$defs/"+name});
  assert.ok(result.valid,result.errors.map(String).join("; "));
}
const t=fixture.template,e=fixture.expected;
assert.equal(e["2d"].angle,t.angle2d);assert.equal(e["2d"].radius,t.radius2d);
assert.equal(e["3d"].radius,t.radius);assert.notEqual(t.angle2d,t.t);assert.notEqual(t.radius2d,t.radius);
assert.deepEqual(e["3d"].position,t.point);assert.deepEqual(e["3d"].direction,t.direction);
const point=vec2.scale(vec2.create(),vec2.fromValues(Math.cos(t.angle2d),Math.sin(t.angle2d)),t.radius2d);
assert.ok(point.every((v,i)=>Math.abs(v-fixture.expectedBoardPoint[i])<1e-6));
console.log("Grip schema and independent gl-matrix polar projection passed; no Rust event executed");
