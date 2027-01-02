import { expect, test, vi } from "vitest";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { Texture } from "three";
import { openPendingWorldSurfaceV1 } from "../../🧊️pending-mesh/🟦️.ts";
import { modelGlbStepsV1 } from "../../../🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";

function fixture(): Uint8Array<ArrayBuffer> {
  const obj = new TextEncoder().encode("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
  const steps = modelGlbStepsV1("triangle.obj", "", obj, 1_000_000);
  let result = steps.next(); while (!result.done) result = steps.next();
  return result.value;
}

test("pending surface matches Three and releases its owned scene exactly once", async () => {
  const glb = fixture();
  const reference = await new GLTFLoader().parseAsync(glb.buffer, "");
  const surface = await openPendingWorldSurfaceV1(new File([glb], "triangle.glb", { type: "model/gltf-binary" }), new AbortController().signal);
  let mesh: any, oracle: any;
  surface.scene.traverse(child => { if ((child as any).isMesh) mesh = child; });
  reference.scene.traverse(child => { if ((child as any).isMesh) oracle = child; });
  expect(Array.from(mesh.geometry.getAttribute("position").array)).toEqual(Array.from(oracle.geometry.getAttribute("position").array));
  const geometry = vi.spyOn(mesh.geometry, "dispose"), material = vi.spyOn(mesh.material, "dispose");
  const close = vi.fn(), texture = new Texture({ close } as unknown as HTMLImageElement), disposeTexture = vi.spyOn(texture, "dispose");
  mesh.material.map = texture; mesh.material.emissiveMap = texture;
  surface.release(); surface.release();
  expect(geometry).toHaveBeenCalledTimes(1); expect(material).toHaveBeenCalledTimes(1);
  expect(disposeTexture).toHaveBeenCalledTimes(1); expect(close).toHaveBeenCalledTimes(1);
});

test("cancelled pending input never opens", async () => {
  const controller = new AbortController(); controller.abort();
  await expect(openPendingWorldSurfaceV1(new File([fixture()], "triangle.glb"), controller.signal)).rejects.toMatchObject({ name: "AbortError" });
});

test("an abort during decoding retires the late scene", async () => {
  const glb = fixture(), parsed = await new GLTFLoader().parseAsync(glb.buffer, "");
  let mesh: any;
  parsed.scene.traverse(child => { if ((child as any).isMesh) mesh = child; });
  const geometry = vi.spyOn(mesh.geometry, "dispose"), material = vi.spyOn(mesh.material, "dispose");
  let finish!: (value: typeof parsed) => void, started!: () => void;
  const decoding = new Promise<typeof parsed>(resolve => { finish = resolve; });
  const invoked = new Promise<void>(resolve => { started = resolve; });
  const decode = vi.spyOn(GLTFLoader.prototype, "parseAsync").mockImplementation(() => { started(); return decoding; });
  try {
    const controller = new AbortController();
    const pending = openPendingWorldSurfaceV1(new File([glb], "triangle.glb"), controller.signal);
    await invoked;
    controller.abort(); finish(parsed);
    await expect(pending).rejects.toMatchObject({ name: "AbortError" });
    expect(geometry).toHaveBeenCalledTimes(1); expect(material).toHaveBeenCalledTimes(1);
  } finally { decode.mockRestore(); }
});
