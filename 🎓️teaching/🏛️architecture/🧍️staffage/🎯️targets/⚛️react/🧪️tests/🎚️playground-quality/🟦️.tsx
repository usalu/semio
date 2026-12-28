/** 🎚️ Composed quality exports compared with independent model readers.
 * @see ./🥒️.feature */
import { describe, expect, it } from "vitest";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { FBXLoader } from "three/examples/jsm/loaders/FBXLoader.js";
import { TRACK_DEFAULTS, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { preparePlayground } from "../../🔨️modules/🧪️playground/🧊️model/🏭️prepare/🟦️.ts";
import { prepareModel } from "../../🔨️modules/🧊️spatial/🏭️prepare/🟦️.ts";
import { encodePlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const volume = sampleFigure.volumes["100"];
if (volume.status !== "authored") throw new Error("fixture needs authored volume");
const torso = volume.body.find((solid) => solid.id === "torso");
if (torso?.kind !== "loft") throw new Error("fixture needs a loft");
const shoe = volume.body.find((solid) => solid.id === "shoe-l");
if (shoe?.kind !== "extrude") throw new Error("fixture needs an extrusion");
const asset = (id: string, fixed: boolean) => ({ ...sampleFigure, id, volumes: { ...sampleFigure.volumes, "100": { ...volume, body: [fixed ? shoe : torso], thermal: volume.thermal.filter((solid) => "of" in solid && solid.of === (fixed ? "shoe-l" : "torso")) } } });
const adaptive = asset("adaptive", false), fixed = asset("fixed", true);
const placement = (id: string, xM: number): Placement => ({ ...TRACK_DEFAULTS, id, asset: id, xM, zM: 0, yawDeg: 0, pick: { kind: "clip", clip: "walk" }, offsetS: 0, mirrored: false, path: [{ xM: xM + 2, zM: 0 }], autoTiming: false, speedMS: 1, loop: false });
const source = { placements: [placement("adaptive", 0), placement("fixed", 4)], assets: new Map([[adaptive.id, adaptive], [fixed.id, fixed]]), scale: 100, view: "light-solid", style: "realistic", language: "en", timelineS: 2 } as const;
const buffer = (bytes: Uint8Array): ArrayBuffer => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
const triangles = (root: { getObjectByName(name: string): any }, slot: string): number => {
  const node = root.getObjectByName(slot);
  expect(node).toBeDefined();
  let count = 0;
  node.traverse((part: any) => { if (part.isMesh) count += (part.geometry.index?.count ?? part.geometry.attributes.position.count) / 3; });
  return count;
};

describe("playground model geometry quality", () => {
  it("preserves placement and animation while refining only adaptive solids while retaining an extrusion in GLB and FBX", async () => {
    const authored = await preparePlayground(source);
    const fine = await preparePlayground(source, {}, (subject, request, control) => prepareModel(subject, { ...request, geometryQuality: "fine" }, control));
    for (const format of ["glb", "fbx"] as const) {
      const decode = async (document: typeof authored) => {
        const bytes = buffer(encodePlaygroundModel(document, format, { scene: "s100-body", variant: "light-solid", report: () => undefined }));
        if (format === "glb") { const result = await new GLTFLoader().parseAsync(bytes, ""); return { root: result.scene, animations: result.animations }; }
        const root = new FBXLoader().parse(bytes, "");
        return { root, animations: root.animations };
      };
      const first = await decode(authored), second = await decode(fine);
      expect(triangles(second.root, "slot-0")).toBeGreaterThan(triangles(first.root, "slot-0"));
      expect(triangles(second.root, "slot-1")).toBe(triangles(first.root, "slot-1"));
      for (const slot of ["slot-0", "slot-1"]) expect(second.root.getObjectByName(slot)?.position.toArray()).toEqual(first.root.getObjectByName(slot)?.position.toArray());
      expect(second.animations[0]?.duration).toBeCloseTo(first.animations[0]!.duration);
      expect(second.animations[0]?.tracks.map((track) => track.name)).toEqual(first.animations[0]!.tracks.map((track) => track.name));
    }
  }, 90000);
});

it("terminates fine preparation on cancellation without producing a file", async () => {
  const { vi } = await import("vitest");
  const { exportFinePlaygroundModel } = await import("../../🔨️modules/🧪️playground/📤️export/🧊️model/🎚️quality/🟦️.ts");
  const terminate = vi.fn(), postMessage = vi.fn();
  vi.stubGlobal("Worker", class { terminate = terminate; postMessage = postMessage; onmessage = null; onerror = null; });
  try {
    const controller = new AbortController();
    const pending = exportFinePlaygroundModel(source, "glb", { signal: controller.signal });
    controller.abort();
    await expect(pending).rejects.toMatchObject({ name: "AbortError" });
    expect(postMessage).toHaveBeenCalledOnce();
    expect(terminate).toHaveBeenCalledOnce();
  } finally { vi.unstubAllGlobals(); }
});
