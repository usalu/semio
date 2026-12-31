import { expect, test } from "bun:test";
import { NodeIO } from "@gltf-transform/core";
import Ajv2020 from "ajv/dist/2020";
import validator from "gltf-validator";
import { Quaternion, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import cases from "./assembly.json";
import schema from "../../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-assembly.schema.json";
import { BREP_ASSEMBLY_EXTENSION, brepAssemblyParts, validateBrepAssemblyOwnership } from "../../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-assembly.ts";
import { brepRawBufferView } from "../../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts";
import { writeMeshPartsV1 } from "../🟦️.ts";

const source = new Uint8Array([83,66,82,80,1,1,1,1,0,1,0,0,0,65,99]);
const topology = new TextEncoder().encode('{"version":1,"edges":[]}');
const pad = (n: number) => (4 - n % 4) % 4;
function make(document: any, chunks: Uint8Array[]): Uint8Array {
  const binary = Buffer.concat(chunks.map(x => Buffer.from(x)));
  document.buffers = [{ byteLength: binary.length }];
  const raw = Buffer.from(JSON.stringify(document)), json = Buffer.concat([raw, Buffer.alloc(pad(raw.length), 32)]), bin = Buffer.concat([binary, Buffer.alloc(pad(binary.length))]);
  const out = Buffer.alloc(28 + json.length + bin.length);
  out.write('glTF'); out.writeUInt32LE(2, 4); out.writeUInt32LE(out.length, 8); out.writeUInt32LE(json.length, 12); out.write('JSON', 16); json.copy(out, 20); out.writeUInt32LE(bin.length, 20 + json.length); out.write('BIN\0', 24 + json.length); bin.copy(out, 28 + json.length);
  return out;
}
function original(): Uint8Array {
  const points = new Float32Array([0,0,0, 1,0,0, 0,1,0]);
  const pos = new Uint8Array(points.buffer), extra = new Uint8Array(pad(source.length));
  return make({asset:{version:'2.0'},scene:0,scenes:[{nodes:[0]}],nodes:[{mesh:0}],meshes:[{primitives:[{attributes:{POSITION:0}}]}],accessors:[{bufferView:0,componentType:5126,count:3,type:'VEC3',min:[0,0,0],max:[1,1,0]}],bufferViews:[{buffer:0,byteOffset:0,byteLength:pos.length},{buffer:0,byteOffset:pos.length,byteLength:source.length},{buffer:0,byteOffset:pos.length+source.length+extra.length,byteLength:topology.length}],extensionsUsed:['SEMIO_brep','SEMIO_brep_topology'],extensions:{SEMIO_brep:{bufferView:1},SEMIO_brep_topology:{bufferView:2}}},[pos,source,extra,topology]);
}
function unpack(bytes: Uint8Array) {
  const b=Buffer.from(bytes), n=b.readUInt32LE(12), document=JSON.parse(b.subarray(20,20+n).toString());
  const binary=b.subarray(28+n); return {document,binary};
}
const control = { signal: new AbortController().signal, progress: () => {} };
const parts = cases.parts.map((p,i) => ({...p, rotation:p.rotation as [number,number,number,number], translation:p.translation as [number,number,number], scale:p.scale as [number,number,number], url:String(i)}));
const read = async () => original();

test('remaps source and display per posed part and preserves bytes', async () => {
  const file=await writeMeshPartsV1({format:'glb',parts},{...control,read});
  const bytes=new Uint8Array(await file.arrayBuffer()), {document,binary}=unpack(bytes);
  const value=document.extensions[BREP_ASSEMBLY_EXTENSION];
  expect(new Ajv2020().validate(schema,value)).toBe(true);
  const rows=brepAssemblyParts(value)!; expect(rows).toHaveLength(2);
  expect(document.extensions.SEMIO_brep).toBeUndefined(); expect(document.extensions.SEMIO_brep_topology).toBeUndefined();
  for (const [i,row] of rows.entries()) {
    const get=(index:number) => {const view=document.bufferViews[index]; return binary.subarray(view.byteOffset,view.byteOffset+view.byteLength)};
    expect(get(row.sourceBufferView!)).toEqual(Buffer.from(source)); expect(get(row.topologyBufferView!)).toEqual(Buffer.from(topology));
    expect(document.nodes[row.node].translation).toEqual([parts[i]!.translation[0],parts[i]!.translation[2],-parts[i]!.translation[1]]);
  }
  expect((await new NodeIO().readBinary(bytes)).getRoot().listScenes()).toHaveLength(1);
  const gltf=await new GLTFLoader().parseAsync(bytes.slice().buffer, ''); expect(gltf.scene.children).toHaveLength(2);
  gltf.scene.updateMatrixWorld(true);
  for (const [i,row] of rows.entries()) {
    const node=await gltf.parser.getDependency('node',row.node);
    const part=parts[i]!, [x,y,z]=part.translation, [qx,qy,qz,qw]=part.rotation, [sx,sy,sz]=part.scale;
    const expected=new Vector3(sx,0,0).applyQuaternion(new Quaternion(qx,qz,-qy,qw)).add(new Vector3(x,z,-y));
    expect(new Vector3(1,0,0).applyMatrix4(node.matrixWorld).distanceTo(expected)).toBeLessThan(1e-10);
  }
  const nested=await writeMeshPartsV1({format:'glb',parts:[{...parts[0]!,url:'nested'}]},{...control,read:async()=>bytes});
  expect(brepAssemblyParts(unpack(new Uint8Array(await nested.arrayBuffer())).document.extensions[BREP_ASSEMBLY_EXTENSION])).toHaveLength(2);
});

test('rejects duplicate and malformed ownership', async () => {
  for (const rows of [[{node:0,sourceBufferView:1},{node:0,sourceBufferView:2}],[{node:0,sourceBufferView:1,topologyBufferView:1}],[{node:0}]]) expect(() => brepAssemblyParts({parts:rows})).toThrow();
  const bytes=original(), {document,binary}=unpack(bytes); document.extensions.SEMIO_brep_topology.bufferView=1;
  const malformed=make(document,[binary.subarray(0,document.buffers[0].byteLength)]);
  await expect(writeMeshPartsV1({format:'glb',parts},{...control,read:async()=>malformed})).rejects.toThrow();
});


test('requires disjoint reachable anchors and undeformed display meshes', () => {
  const mesh={primitives:[{attributes:{POSITION:0}}]};
  const doc={scene:0,scenes:[{nodes:[0]}],nodes:[{children:[1,2]}, {mesh:0}, {mesh:0}],meshes:[mesh]};
  const rows=[{node:1,topologyBufferView:0},{node:2,sourceBufferView:1}];
  expect(() => validateBrepAssemblyOwnership(doc, rows)).not.toThrow();
  expect(() => validateBrepAssemblyOwnership(doc,[{node:0,sourceBufferView:0},rows[0]!])).toThrow();
  expect(() => validateBrepAssemblyOwnership(doc,[{node:3,sourceBufferView:0}])).toThrow();
  const repeated=structuredClone(doc); repeated.nodes[2]!.children=[1];
  expect(() => validateBrepAssemblyOwnership(repeated,rows)).toThrow();
  const skinned=structuredClone(doc); (skinned.nodes[1] as any).skin=0;
  expect(() => validateBrepAssemblyOwnership(skinned,rows)).toThrow();
  const morph=structuredClone(doc); (morph.meshes[0]!.primitives[0] as any).targets=[{}];
  expect(() => validateBrepAssemblyOwnership(morph,rows)).toThrow();
  const instanced=structuredClone(doc); (instanced.nodes[1] as any).extensions={EXT_mesh_gpu_instancing:{}};
  expect(() => validateBrepAssemblyOwnership(instanced,rows)).toThrow();
});

test('single unposed source remains exact and source-only assembly is retained', async () => {
  const input=original();
  const exact=await writeMeshPartsV1({format:'glb',parts:[{...parts[0]!,translation:[0,0,0],url:'source'}]},{...control,read:async()=>input});
  expect(Buffer.from(await exact.arrayBuffer())).toEqual(Buffer.from(input));
  const {document,binary}=unpack(input); delete document.extensions.SEMIO_brep_topology; document.extensionsUsed=['SEMIO_brep'];
  const only=make(document,[binary.subarray(0,document.buffers[0].byteLength)]);
  const result=await writeMeshPartsV1({format:'glb',parts:[parts[0]!]},{...control,read:async()=>only});
  const row=brepAssemblyParts(unpack(new Uint8Array(await result.arrayBuffer())).document.extensions[BREP_ASSEMBLY_EXTENSION])![0]!;
  expect(row.sourceBufferView).toBeDefined(); expect(row.topologyBufferView).toBeUndefined();
});


test("bounded active-scene ownership agrees with the independent glTF validator", async () => {
  for (const fixture of cases.sceneOwnership) {
    const { document, binary } = unpack(original());
    document.scenes[0].nodes = fixture.roots;
    document.nodes = fixture.children.map((children, index) => ({
      ...(children.length ? { children } : {}),
      ...(fixture.meshNodes.includes(index) ? { mesh: 0 } : {}),
    }));
    if (fixture.invalidPrimitive) document.meshes[0].primitives = [null];
    const parts = fixture.anchors.map((node, index) => ({ node, topologyBufferView: index + 1 }));
    const verify = () => validateBrepAssemblyOwnership(document, parts);
    if (fixture.valid) expect(verify, fixture.name).not.toThrow();
    else expect(verify, fixture.name).toThrow("GLB BRep assembly scene ownership is invalid");
    const bytes = make(document, [binary.subarray(0, document.buffers[0].byteLength)]);
    const result = await validator.validateBytes(bytes);
    expect(result.issues.numErrors === 0, fixture.name).toBe(fixture.valid);
  }
});


test("BRep attachments require plain bounded views", () => {
  for (const fixture of cases.attachmentView) {
    const view = brepRawBufferView(fixture.view, 32);
    expect(view !== undefined, fixture.name).toBe(fixture.accepted);
    if (view) {
      const buffer = fixture.view.buffer;
      if (typeof buffer !== "number") throw new Error("Accepted fixture must name its buffer");
      expect(view).toEqual({ buffer, byteOffset: fixture.view.byteOffset ?? 0, byteLength: fixture.view.byteLength });
    }
  }
});
