import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import {Validator} from "jsonschema";
import {quat,vec3} from "gl-matrix";
const dir=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/",read=p=>JSON.parse(readFileSync(p,"utf8"));
const schema=read(dir+"🔣️puzzle5d-unplaced-presentation.json"),fixture=read(dir+"🧪️puzzle5d-unplaced-presentation.json"),validator=new Validator();
const valid=value=>validator.validate(value,schema);assert(valid(fixture).valid);
for(const kind of ["snapshot","dsl"]){const bytes=readFileSync(fixture.source[kind+"Path"]);assert.equal(createHash("sha256").update(bytes).digest("hex"),fixture.source[kind+"Sha256"]);}
const authored=read(fixture.source.snapshotPath),forest=fixture.cases.find(x=>x.name==="authored-forest"),d=forest.document;
assert.equal(d.id,authored.partKind.id);assert.deepEqual(d.presentation2d,authored.part2d);assert.deepEqual(d.presentation3d,authored.part3d);assert.deepEqual(d.grips,authored.grips);assert.deepEqual(forest.sourceView,{camera2d:authored.camera2d,camera3d:authored.camera3d});
// Independent reference split/join describes expected owner content, not the native store.
const split=value=>({kit:{id:value.id},extra:{id:value.id,presentation2d:structuredClone(value.presentation2d),presentation3d:structuredClone(value.presentation3d),grips:structuredClone(value.grips)}});
const join=({kit,extra})=>{assert.equal(kit.id,extra.id);return {id:kit.id,presentation2d:extra.presentation2d,presentation3d:extra.presentation3d,grips:extra.grips}};
for(const c of fixture.cases){assert.deepEqual(join(split(c.document)),c.document);for(const g of c.document.grips){assert(Number.isFinite(g.angle)&&Number.isFinite(g.radius2d)&&Number.isFinite(g.radius3d));}}
const g=fixture.cases[1].document.grips[0];assert.notEqual(g.angle,g.radius2d);assert.notEqual(g.radius2d,g.radius3d);const q=quat.fromValues(...fixture.cases[1].document.presentation3d.orientation),v=vec3.transformQuat(vec3.create(),vec3.fromValues(1,0,0),q);assert(Math.abs(v[0])<1e-6&&Math.abs(v[1]-1)<1e-6);
const absent=fixture.cases[2].document;assert(!("orientation" in absent.presentation3d));assert("orientation" in d.presentation3d);
for(const bad of [{field:"radius2d",value:"11"},{field:"direction",value:[0,1]},{field:"id",value:""}]){const candidate=structuredClone(fixture);candidate.cases[1].document.grips[0][bad.field]=bad.value;assert(!valid(candidate).valid,bad.field);}
assert.equal(fixture.expected.destinationRopeKinds.includes(authored.gripKinds[0].defaultRopeKind),false);assert.equal(fixture.expected.publishOnRefusal,false);assert.equal(fixture.expected.completeSourceRoundTrip,false);console.log("unplaced presentation and asymmetric grip specification validated; native stores not exercised");
