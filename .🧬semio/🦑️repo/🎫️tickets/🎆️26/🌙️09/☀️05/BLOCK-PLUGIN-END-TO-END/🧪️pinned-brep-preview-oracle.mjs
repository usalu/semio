import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { validateBytes } from "gltf-validator";
import { Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { verifyThroughHoleTriangles } from "./🧪️brep-through-hole-oracle.mjs";
const dir = new URL("./🗑️generated/", import.meta.url);
const fixture=JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json","utf8"));
const sphere=JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json","utf8")).completeSphere;
for(const name of ["Window","Cylinder","Sphere"]){
 const glb=await readFile(new URL(`pinned-${name}-preview.glb`,dir));const carrier=await readFile(new URL(`pinned-${name}.sbrep`,dir));
 assert.equal(glb.toString("ascii",0,4),"glTF");assert.equal(glb.readUInt32LE(8),glb.length);const end=20+glb.readUInt32LE(12);const json=JSON.parse(glb.toString("utf8",20,end));assert.ok(json.extensionsUsed.includes("SEMIO_brep"));const view=json.bufferViews[json.extensions.SEMIO_brep.bufferView];const start=end+8+(view.byteOffset??0);assert.deepEqual(glb.subarray(start,start+view.byteLength),carrier);
 const report=await validateBytes(glb,{uri:`${name}.glb`});assert.equal(report.issues.numErrors,0,JSON.stringify(report.issues.messages));
 const model=await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer,"");const meshes=model.scene.getObjectsByProperty("isMesh",true);assert.equal(meshes.length,1);const geometry=meshes[0].geometry,positions=geometry.getAttribute("position"),indices=geometry.index;assert.ok(indices);const triangles=Array.from({length:indices.count/3},(_,i)=>[0,1,2].map(c=>new Vector3().fromBufferAttribute(positions,indices.getX(i*3+c))));
 if(name==="Window")verifyThroughHoleTriangles(triangles,fixture.throughHole.expectedVolume);
 if(name==="Cylinder"){const law=fixture.periodicCylinder;assert.equal(positions.count,law.solidVertices);assert.equal(triangles.length,law.solidTriangles);assert.ok(Array.from({length:law.subdivisions*2},(_,i)=>[0,1,2].map(c=>indices.getX(i*3+c))).some(face=>face.includes(0)&&face.includes(law.sideVertices-2)));const volume=triangles.reduce((v,[a,b,c])=>v+a.dot(b.clone().cross(c))/6,0),expected=Math.PI*law.radius**2*(law.height[1]-law.height[0]);assert.ok(Math.abs(volume-expected)<expected*.02);}
 if(name==="Sphere"){assert.equal(positions.count,sphere.expectedVertices);assert.equal(triangles.length,sphere.expectedTriangles);const center=new Vector3(sphere.center[0],sphere.center[2],-sphere.center[1]);const normals=geometry.getAttribute("normal");for(let i=0;i<positions.count;i++){const radial=new Vector3().fromBufferAttribute(positions,i).sub(center);assert.ok(Math.abs(radial.length()-sphere.radius)<1e-7);assert.ok(radial.normalize().dot(new Vector3().fromBufferAttribute(normals,i))>.99999);}const edges=new Map();for(let i=0;i<indices.count;i+=3){const face=[0,1,2].map(j=>indices.getX(i+j));for(let j=0;j<3;j++){const a=face[j],b=face[(j+1)%3],key=JSON.stringify([Math.min(a,b),Math.max(a,b)]);edges.set(key,(edges.get(key)??0)+1);}}assert.ok([...edges.values()].every(n=>n===2));assert.equal(positions.count-edges.size+triangles.length,2);const volume=triangles.reduce((v,points)=>{const [a,b,c]=points.map(p=>p.clone().sub(center));return v+a.dot(b.cross(c))/6;},0);assert.ok(Math.abs(volume-sphere.analyticVolume)<sphere.analyticVolume*sphere.maximumRelativeVolumeError);}
 console.log(name,`vertices=${positions.count}`,`triangles=${triangles.length}`,`glb-sha256=${createHash("sha256").update(glb).digest("hex")}`);
}
