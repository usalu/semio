import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import validator from "gltf-validator";
import { Matrix4, Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
const root = new URL("../../../../../../../", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json", root), "utf8")).throughHole;
const original = readFileSync(new URL("./🗑️generated/pinned-Window.sbrep", import.meta.url));
const matrix = new Matrix4().set(1,0,0,0, 0,0,1,0, 0,-1,0,0, 0,0,0,1);
const points = fixture.vertices.map((row: number[]) => new Vector3(...row as [number,number,number]).applyMatrix4(matrix));
const pairs = new Set<string>();
for (const face of fixture.faces) for (const ring of [face.vertices,...(face.holes ?? [])]) for (let i=0;i<ring.length;i++) pairs.add([ring[i],ring[(i+1)%ring.length]].sort((a,b)=>a-b).join(":"));
const law=JSON.parse(readFileSync(new URL("./🧫️window-linework-owner.json", import.meta.url), "utf8"));
for (const row of law.cases) {
  const name = `owner-${row.id}`;
  const bytes = readFileSync(new URL(`./🗑️generated/window-${name}.glb`, import.meta.url));
  assert.equal(bytes.length,row.glbBytes);assert.ok(bytes.length <= law.glbCap);
  const report = await validator.validateBytes(new Uint8Array(bytes));
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const length=bytes.readUInt32LE(12), doc=JSON.parse(bytes.toString("utf8",20,20+length)), binary=28+length;
  const get=(id: number) => {const view=doc.bufferViews[id];return bytes.subarray(binary+(view.byteOffset??0),binary+(view.byteOffset??0)+view.byteLength)};
  const expected = Buffer.concat([original,Buffer.alloc(row.carrierBytes-original.length)]);
  assert.deepEqual(get(doc.extensions.SEMIO_brep.bufferView),expected);
  if (!row.topology) {assert.equal(doc.extensions.SEMIO_brep_topology, undefined);continue;}
  const topology=JSON.parse(get(doc.extensions.SEMIO_brep_topology.bufferView).toString("utf8"));
  assert.equal(topology.version,1);assert.equal(topology.edges.length,law.edgeCount);
  const actual = new Set<string>();
  for(const {curve} of topology.edges){assert.equal(curve.kind,"line");assert.deepEqual(curve.range,[0,1]);const a=new Vector3(...curve.origin),b=a.clone().add(new Vector3(...curve.direction));const i=points.findIndex((v:Vector3)=>v.distanceTo(a)<1e-14),j=points.findIndex((v:Vector3)=>v.distanceTo(b)<1e-14);assert.ok(i>=0&&j>=0&&i!==j);actual.add([i,j].sort((a,b)=>a-b).join(":"));}
  assert.deepEqual(actual,pairs);
  const parsed=await new GLTFLoader().parseAsync(new Uint8Array(bytes).buffer,"");let meshes=0;parsed.scene.traverse(node=>{if((node as {isMesh?:boolean}).isMesh)meshes++});assert.equal(meshes,1);
}
console.log("PASS live Window owner GLB: exact carrier, 24 Three.js edges and glTF Validator");
