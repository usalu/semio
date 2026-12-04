// 🧮 Compare the browser geometry oracle with independently parsed mesh fixtures.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import vm from "node:vm";
import {OBJLoader} from "three/addons/loaders/OBJLoader.js";
import {STLLoader} from "three/addons/loaders/STLLoader.js";
import {GLTFLoader} from "three/addons/loaders/GLTFLoader.js";

const root = new URL("./", import.meta.url);
const oracle = vm.runInNewContext(readFileSync(new URL("edited-mesh-oracle.js", root), "utf8"), {TextDecoder, DataView, Number, Math});
const positions = [[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,.8],[1,0,.8],[1,1,.8],[0,1,.8]];
const faces = [[0,2,1],[0,3,2],[4,5,6],[4,6,7],[0,1,5],[0,5,4],[1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,0,4],[3,4,7]];
const obj = new TextEncoder().encode(positions.map(v=>`v ${v.join(" ")}\n`).join("")+faces.map(f=>`f ${f.map(i=>i+1).join(" ")}\n`).join(""));
const stl = new Uint8Array(84 + faces.length * 50), view = new DataView(stl.buffer);
view.setUint32(80, faces.length, true);
faces.forEach((face,i)=>face.forEach((index,j)=>positions[index].forEach((value,k)=>view.setFloat32(84+i*50+12+j*12+k*4,value,true))));
const loadedObj = new OBJLoader().parse(new TextDecoder().decode(obj)).children[0].geometry;
const loadedStl = new STLLoader().parse(stl.buffer);
for (const geometry of [loadedObj, loadedStl]) {
  geometry.computeBoundingBox();
  const size = geometry.boundingBox.max.clone().sub(geometry.boundingBox.min);
  assert.ok(Math.abs(size.x * size.y * size.z - .8) < 1e-6);
}
for (const [kind, bytes] of [["obj", obj], ["stl", stl]]) {
  assert.ok(Math.abs(oracle(bytes,kind,.8,1).volume-.8) < 1e-6);
  assert.throws(()=>oracle(bytes,kind,1,1));
  assert.throws(()=>oracle(bytes,kind,.7,1));
  assert.throws(()=>oracle(new Uint8Array([0,1,2]),kind,.8,1));
  assert.throws(()=>oracle(new Uint8Array(24577),kind,.8,1));
}
const uncutObj = new TextEncoder().encode(new TextDecoder().decode(obj).replaceAll("0.8", "1"));
const uncutStl = stl.slice(), uncutView = new DataView(uncutStl.buffer);
faces.forEach((face,i)=>face.forEach((index,j)=>{if (positions[index][2] > 0) uncutView.setFloat32(84+i*50+12+j*12+8,1,true)}));
assert.throws(()=>oracle(uncutObj,"obj",.8,1));
assert.throws(()=>oracle(uncutStl,"stl",.8,1));
const binary = Buffer.alloc(96+72);
positions.forEach((v,i)=>v.forEach((x,j)=>binary.writeFloatLE(x,i*12+j*4)));
faces.flat().forEach((x,i)=>binary.writeUInt16LE(x,96+i*2));
const document = {asset:{version:"2.0"},scene:0,scenes:[{nodes:[0]}],nodes:[{mesh:0}],meshes:[{primitives:[{attributes:{POSITION:0},indices:1,mode:4}]}],buffers:[{byteLength:binary.length}],bufferViews:[{buffer:0,byteOffset:0,byteLength:96},{buffer:0,byteOffset:96,byteLength:72}],accessors:[{bufferView:0,componentType:5126,count:8,type:"VEC3",min:[0,0,0],max:[1,1,.8]},{bufferView:1,componentType:5123,count:36,type:"SCALAR"}]};
let text=Buffer.from(JSON.stringify(document)); text=Buffer.concat([text,Buffer.alloc((4-text.length%4)%4,32)]);
const header=Buffer.alloc(20), binHeader=Buffer.alloc(8);
header.write("glTF");header.writeUInt32LE(2,4);header.writeUInt32LE(28+text.length+binary.length,8);header.writeUInt32LE(text.length,12);header.write("JSON",16);binHeader.writeUInt32LE(binary.length);binHeader.write("BIN\0",4);
const glb=Buffer.concat([header,text,binHeader,binary]);
const gltf=await new GLTFLoader().parseAsync(glb.buffer.slice(glb.byteOffset,glb.byteOffset+glb.byteLength), "");
const glbGeometry=gltf.scene.children[0].geometry; glbGeometry.computeBoundingBox();
assert.ok(Math.abs(glbGeometry.boundingBox.max.z-.8)<1e-6);
assert.ok(Math.abs(oracle(glb,"glb",.8,1).volume-.8)<1e-6);
assert.throws(()=>oracle(glb.subarray(0,20),"glb",.8,1));
assert.throws(()=>oracle(glb,"glb",1,1));
const openGlb=Buffer.from(glb);openGlb.writeUInt16LE(faces[0][0],28+text.length+96+2);
assert.throws(()=>oracle(openGlb,"glb",.8,1));
const scenario = JSON.parse(readFileSync(new URL("process-actions-edited-roundtrip.json", root)));
for (const format of ["obj", "stl", "glb", "step"]) {
  const saved = scenario.find(s=>s.save?.path===`@run/edited.${format}`);
  const upload = scenario.find(s=>s.files?.paths?.includes(`@run/edited.${format}`));
  assert.ok(saved && upload && scenario.indexOf(saved)<scenario.indexOf(upload));
  const reload = scenario.find(s=>s.name===`E-${format} reloaded edited geometry`);
  assert.ok(reload.js.includes("window.__edited.vol"));
  assert.ok(reload.js.includes("d.steps.n===0"));
  if(format!=="step") assert.ok(scenario.find(s=>s.name===`E-${format} export edited geometry`).js.includes("const check=(bytes, format, expected, before"));
  if(format==="step" || format==="glb") {
    assert.ok(reload.js.includes("exceeds the size limit"));
    assert.ok(reload.js.includes("h.json(d)===h.json(window.__beforeLoad)"));
    assert.ok(reload.js.includes("window.__exportSizes["));
  }
}
