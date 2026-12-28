import { readFileSync, existsSync } from "node:fs";
import { createRequire } from "node:module";
import { strict as assert } from "node:assert";
const require = createRequire(process.cwd() + "/package.json");
const { Validator } = require("jsonschema");
const { vec3, quat } = require("gl-matrix");
const { NodeIO } = require("@gltf-transform/core");
const { ALL_EXTENSIONS } = require("@gltf-transform/extensions");
const base = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️block5d-rich-references.json"));
const read = p => JSON.parse(readFileSync(p));
const artifact = read(base + "🔣️.json"), snapshot = read(base + "📸️snapshot/🔣️.json");
const validator = new Validator(); validator.addSchema(artifact,artifact.$id);
const testSchema = read(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🔣️block5d-rich-references.json");
assert.ok(validator.validate(fixture,testSchema).valid);
const unique = xs => { const ids = xs.map(x=>x.id); assert.equal(new Set(ids).size,ids.length); return new Set(ids); };
const references = (s,ropeKinds) => {
  unique(s.representations); const kinds = unique(s.gripKinds); unique(s.grips); unique(s.compatibility);
  for(const g of s.grips) assert.ok(kinds.has(g.gripKind),"unresolved-grip-kind");
  for(const r of s.compatibility) { assert.ok(kinds.has(r.source),"unresolved-grip-kind"); assert.ok(kinds.has(r.target),"unresolved-grip-kind"); }
  const ropes = unique(ropeKinds); for(const k of s.gripKinds) if(k.defaultRopeKind) assert.ok(ropes.has(k.defaultRopeKind),"unresolved-rope-kind");
};
for(const c of fixture.sourceCases) {
  const s = read(c.sourcePath), result = validator.validate(s,snapshot); assert.ok(result.valid,result.errors.map(String).join("; "));
  assert.equal(s.partKind.id,c.partId); assert.equal(s.representations[0].id,c.representationId); assert.equal(s.representations[0].meshUrl,c.meshUrl);
  assert.equal(s.grips[0].id,c.gripId); assert.equal(s.grips[0].gripKind,c.gripKindId);
  assert.deepEqual([s.gripKinds[0].name,s.gripKinds[0].label,s.gripKinds[0].color,s.gripKinds[0].defaultRopeKind],[c.gripName,c.gripLabel,c.color,c.defaultRopeKind]);
  assert.deepEqual(s.part3d.orientation,c.orientation); assert.equal(s.part2d.shape,"circle"); assert.equal(c.firstBoundedProducerRefusal,"part2d");
  references(s,fixture.referenceEnvironment.ropeKinds); assert.throws(()=>references(s,[]),/unresolved-rope-kind/);
  const broken=structuredClone(s); broken.grips[0].gripKind="missing"; assert.throws(()=>references(broken,fixture.referenceEnvironment.ropeKinds),/unresolved-grip-kind/);
  const doc = await new NodeIO().registerExtensions(ALL_EXTENSIONS).readBinary(new Uint8Array(readFileSync(c.candidateLocalGlb))); assert.ok(doc.getRoot().listMeshes().length>0);
}
const rich = read(fixture.richFixturePath).source; rich.gripKinds[0].defaultRopeKind="rope.link"; references(rich,fixture.referenceEnvironment.ropeKinds);
assert.deepEqual(fixture.richMeshCandidates.map(x=>x.url),rich.representations.map(x=>x.meshUrl));
for(const x of fixture.richMeshCandidates) { const doc=await new NodeIO().registerExtensions(ALL_EXTENSIONS).readBinary(new Uint8Array(readFileSync(x.local))); assert.ok(doc.getRoot().listMeshes().length>0); }
const broken=structuredClone(rich); broken.compatibility[0].target="absent"; assert.throws(()=>references(broken,fixture.referenceEnvironment.ropeKinds),/unresolved-grip-kind/);
const byId = new Map([...rich.gripKinds,{id:"unrelated",name:"Other"}].map(x=>[x.id,x]));
const owned = ids => { assert.ok(Array.isArray(ids),"unknown-source-membership"); assert.equal(new Set(ids).size,ids.length); return ids.map(id=>{assert.ok(byId.has(id),"unresolved-grip-kind"); return byId.get(id)}); };
assert.deepEqual(owned(rich.gripKinds.map(x=>x.id)),rich.gripKinds);
assert.throws(()=>owned(undefined),/unknown-source-membership/); assert.throws(()=>owned(["missing"]),/unresolved-grip-kind/);
const requireMesh = path => { assert.ok(existsSync(path),"unresolved-mesh-reference"); return path; };
assert.throws(()=>requireMesh(".🧬semio/nonexistent.mesh.glb"),/unresolved-mesh-reference/);
const q=quat.fromValues(...rich.part3d.orientation), rotated=vec3.transformQuat(vec3.create(),vec3.fromValues(1,0,0),q); assert.ok(Math.abs(rotated[0])<1e-6 && Math.abs(rotated[1]-1)<1e-6);
assert.equal(rich.part2d.color,"#123456"); assert.equal(rich.compatibility[0].id,"compat-ab"); assert.equal(rich.compatibility[0].bidirectional,false);
assert.ok(fixture.negativeCases.every(x=>x.mutations===0));
console.log("Reference oracle: two actual Block JSON fixtures validate, grip/compatibility/rope references checked, candidate GLBs parsed, and asymmetric quaternion checked. Runtime route and native import remain untested.");
