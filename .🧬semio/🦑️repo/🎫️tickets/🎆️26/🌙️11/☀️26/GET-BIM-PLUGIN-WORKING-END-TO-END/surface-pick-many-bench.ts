import { resolve } from "node:path";
import { performance } from "node:perf_hooks";
import { Ray, Vector3 } from "three";
const { raycastSurfaces } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📐️working-plane/🧱️surface/🟦️.ts"));
const { default: fixture } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧫️fixtures/🧱️surface-pick.json"));
const data = { ...fixture.mesh, normals: [] };
const meshes = Array.from({length: 1000}, (_, i) => ({ id: 'm'+i, data }));
const instances = Array.from({length: 20000}, (_, i) => ({ id: 'i'+i, meshId: 'm'+i%1000, position: [10+i%200, Math.floor(i/200)*3, 0], rotation: [0,0,0,1], scale: [1,1,1] }));
const ray = new Ray(new Vector3(0,0,1), new Vector3(1,0,0));
for(let i=0;i<80;i++) raycastSurfaces(ray, instances, meshes, null);
const samples=[];for(let i=0;i<120;i++){let t=performance.now();raycastSurfaces(ray,instances,meshes,null);samples.push(performance.now()-t)}
samples.sort((a,b)=>a-b);console.log(JSON.stringify({instances:instances.length,meshes:meshes.length,medianMs:samples[60],p95Ms:samples[114],minMs:samples[0],maxMs:samples[119]}));
