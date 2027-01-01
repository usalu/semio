import { test, expect } from "bun:test";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { Texture } from "three";
import { openPendingWorldSurfaceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧊️pending-mesh/🟦️.ts";
import { modelGlbStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";

test("pending surface equals a Three decode and owns a single release", async () => {
  const input = new TextEncoder().encode("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
  const steps = modelGlbStepsV1("triangle.obj", "", input, 1_000_000);
  let frame = steps.next(); while (!frame.done) frame = steps.next();
  const file = new File([frame.value], "triangle.glb", {type:"model/gltf-binary"});
  const oracle = await new GLTFLoader().parseAsync(frame.value.buffer, "");
  const actual = await openPendingWorldSurfaceV1(file, new AbortController().signal);
  let own: any, reference: any;
  actual.scene.traverse(x => {if ((x as any).isMesh) own=x;});
  oracle.scene.traverse(x => {if ((x as any).isMesh) reference=x;});
  expect(Array.from(own.geometry.attributes.position.array)).toEqual(Array.from(reference.geometry.attributes.position.array));
  let geometry=0, material=0, textures=0, images=0;
  own.geometry.addEventListener("dispose",()=>geometry++); own.material.addEventListener("dispose",()=>material++);
  const texture=new Texture({close(){images++}} as any); texture.addEventListener("dispose",()=>textures++);
  own.material.map=texture; own.material.emissiveMap=texture;
  actual.release(); actual.release();
  expect([geometry,material,textures,images]).toEqual([1,1,1,1]);
  const c = new AbortController(); c.abort();
  await expect(openPendingWorldSurfaceV1(file,c.signal)).rejects.toMatchObject({name:"AbortError"});
});

test("abort during the loader's asynchronous decode retires its late resources", async () => {
  const input = new TextEncoder().encode("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
  const steps = modelGlbStepsV1("triangle.obj", "", input, 1_000_000);
  let frame=steps.next(); while(!frame.done) frame=steps.next();
  const parsed=await new GLTFLoader().parseAsync(frame.value.buffer, "");
  let mesh:any; parsed.scene.traverse(x=>{if((x as any).isMesh)mesh=x;});
  let disposed=0;mesh.geometry.addEventListener("dispose",()=>disposed++);
  let finish:any, started:any;
  const pendingDecode=new Promise<any>(resolve=>{finish=resolve;});
  const ready=new Promise<void>(resolve=>{started=resolve;});
  const original=GLTFLoader.prototype.parseAsync;
  GLTFLoader.prototype.parseAsync=function(){started();return pendingDecode;};
  try {
    const controller=new AbortController();
    const pending=openPendingWorldSurfaceV1(new File([frame.value], "triangle.glb"),controller.signal);
    await ready; controller.abort(); finish(parsed);
    await expect(pending).rejects.toMatchObject({name:"AbortError"});
    expect(disposed).toBe(1);
  } finally {GLTFLoader.prototype.parseAsync=original;}
});
