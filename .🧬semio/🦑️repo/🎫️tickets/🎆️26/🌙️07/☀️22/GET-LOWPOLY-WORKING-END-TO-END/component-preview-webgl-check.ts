import assert from "node:assert/strict";
import {resolve,dirname} from "node:path";
import {BufferGeometry,Float32BufferAttribute,Group,Mesh} from "three";
import {LineSegmentsGeometry} from "three/addons/lines/LineSegmentsGeometry.js";
const {WebGLAttributes}=await import(resolve(dirname(require.resolve("three")),"../src/renderers/webgl/WebGLAttributes.js"));
const {bindWorldComponentVertices,createWorldComponentPreview}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🟦️.ts"));
const fixture=await Bun.file(resolve(dirname("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/preview.test.ts"),"gpu-ranges.json")).json();
const values=Array.from({length:fixture.vertexCount*3},(_,i)=>i),ids=Array.from({length:fixture.vertexCount},(_,i)=>i);
const source=new BufferGeometry().setAttribute("position",new Float32BufferAttribute(values,3));
bindWorldComponentVertices(source,ids);
const mesh=new Mesh(source), wide=new Mesh(new LineSegmentsGeometry().setPositions(values));wide.userData.worldComponentLineSource=source;
const group=new Group().add(mesh,wide), preview=createWorldComponentPreview(fixture.sparse);
const observed=[],gl={FLOAT:0x1406,createBuffer:()=>({}),bindBuffer:()=>{},bufferData:()=>{},bufferSubData:(_target,bytes,array,start,count)=>observed.push({bytes,start,count,values:Array.from(array.slice(start,start+count))})};
const gpu=WebGLAttributes(gl),target=0x8892;
const initial = mesh.geometry;
const present = (delta) => {
  const prior = mesh.geometry;
  const stage = preview.stage(group, delta, [0, 0, 0]);
  let step = stage.next();
  while (!step.done) {
    assert.equal(mesh.geometry, prior);
    step = stage.next();
  }
  assert.equal(mesh.geometry, prior);
  assert.equal(step.value, true);
  assert.equal(preview.canPresent(), true);
  preview.present();
  for (const attr of [mesh.geometry.getAttribute("position"), wide.geometry.getAttribute("instanceStart"), wide.geometry.getAttribute("instanceEnd")]) {
    gpu.update(attr, target);
  }
  return mesh.geometry;
};
const firstSlot = present({kind:"translate",dx:7,dy:11,dz:13});
const secondSlot = present({kind:"translate",dx:9,dy:13,dz:15});
assert.notEqual(firstSlot, initial);
assert.notEqual(firstSlot, secondSlot);
assert.deepEqual(observed,[]);
assert.equal(present(null), firstSlot);
const position = mesh.geometry.getAttribute("position");
const first = wide.geometry.getAttribute("instanceStart");
const expected=fixture.sparseRanges.map(range=>({bytes:range.start*4,...range,values:values.slice(range.start,range.start+range.count)}));
assert.deepEqual(observed,[...expected,...expected]);
assert.deepEqual(position.updateRanges,[]);
assert.deepEqual(first.data.updateRanges,[]);
preview.dispose();
assert.equal(mesh.geometry, initial);
console.log(JSON.stringify({exactDeviceBoundCalls:observed.length, fixtureChangedBytes:observed.reduce((sum,row)=>sum+row.count*4,0), fixtureFullBytes:2*values.length*4}));
