import { expect,test } from "bun:test";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import {readFile} from "node:fs/promises";
test("funded mock source streams valid GLB and its exact edge",async()=>{
 const bytes=await readFile(new URL("./🗑️generated/brep-producer-probe.glb",import.meta.url));
 const scene=await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength),""); expect(scene.scene.children.length).toBe(1);
 const n=bytes.readUInt32LE(12),doc=JSON.parse(bytes.subarray(20,20+n).toString());const view=doc.bufferViews[doc.extensions.SEMIO_brep.bufferView];
 const payload=JSON.parse(bytes.subarray(28+n+view.byteOffset,28+n+view.byteOffset+view.byteLength).toString());
 expect(payload).toEqual({version:1,edges:[{id:"7",curve:{kind:"line",origin:[0,0,0],direction:[1,0,0],range:[0,1]}}]});
});
