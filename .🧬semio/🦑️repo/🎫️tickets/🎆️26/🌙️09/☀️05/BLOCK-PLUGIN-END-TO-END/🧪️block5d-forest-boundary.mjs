import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import {Validator} from "jsonschema";
const dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/";
const read=p=>JSON.parse(readFileSync(p,"utf8"));const fixture=read(dir+"🧪️block5d-forest-boundary.json");
const validator=new Validator();assert(validator.validate(fixture,read(dir+"🔣️block5d-forest-boundary.json")).valid);
const base="✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const artifact=read(base+"🔣️.json");validator.addSchema(artifact,artifact.$id);const s=read(fixture.source.snapshotPath);const result=validator.validate(s,read(base+"📸️snapshot/🔣️.json"));assert(result.valid,result.errors.map(String).join("; "));
for(const kind of ["snapshot","dsl"]){const bytes=readFileSync(fixture.source[kind+"Path"]);assert.equal(createHash("sha256").update(bytes).digest("hex"),fixture.source[kind+"Sha256"]);}
const x=fixture.expected;assert.equal(s.partKind.id,x.partId);assert.deepEqual(s.part2d,x.part2d);assert.deepEqual(s.part3d,x.part3d);assert.equal(s.representations[0].id,x.representationId);assert.equal(s.representations[0].meshUrl,x.meshUrl);assert.equal(s.gripKinds[0].id,x.gripKind);assert.equal(s.gripKinds[0].defaultRopeKind,x.defaultRopeKind);assert.deepEqual(s.grips[0],x.grip);assert.deepEqual(s.camera2d,x.camera2d);assert.deepEqual(s.camera3d,x.camera3d);
const dsl=readFileSync(fixture.source.dslPath,"utf8");for(const token of ["shape=circle radius=20","orientation=0,0,0,1",x.meshUrl,"g0 b-l -0.1rad 3 @4.05,4.68,3 ^0,1,0 0.36","rope.link"])assert(dsl.includes(token),token);
const draft=readFileSync(dir+"🗑️generated/🧩️block5d-producer.patch","utf8");assert(draft.includes("definition.part_2d != Default::default() || definition.part_3d != Default::default() || !definition.grips.is_empty()"));assert(draft.includes("!row.default_rope_kind.is_empty()"));
assert.equal(fixture.admission.mutationsOnRefusal,0);assert.notEqual(s.grips[0].radius2d,s.grips[0].radius3d);assert.notEqual(s.grips[0].angle,s.grips[0].radius2d);console.log("authored forest snapshot and DSL boundary witness validated; native admission not executed");
