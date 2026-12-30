import { deflateSync } from "node:zlib";
import { resolve } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { staffageAssetPayload } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🟦️.ts";
import { volumeIndexOf, volumePartOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🌐️vite/🧩️parts/🟦️.ts";
import { indexedAsset, ensureAssetVolumes } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/🧱️asset.ts";

const path = resolve(process.cwd(), "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/👤️sample-figure/🔣️.json");
const payload = staffageAssetPayload(path), index = volumeIndexOf(payload);
const header = deflateSync(payload.json.slice(0, payload.volumeIndex!.headerEnd) + "}").toString("base64");

describe("indexed asset hydration", () => {
  it("exposes exact scale statuses and only hydrates the requested volume", async () => {
    const source = vi.fn(async (_revision, scale) => volumePartOf(payload, scale));
    const asset = indexedAsset({ header, index }, source);
    expect(asset.volumes["50"].status).toBe("authored");
    expect(asset.volumes["100"].status).toBe("authored");
    expect(() => asset.volumes["50"].status === "authored" && asset.volumes["50"].body).toThrow(/not loaded/u);
    await ensureAssetVolumes(asset, [100]);
    expect(asset.volumes["100"]).toEqual(JSON.parse(payload.json).volumes["100"]);
    expect(source).toHaveBeenCalledOnce();
    expect(() => asset.volumes["50"].status === "authored" && asset.volumes["50"].body).toThrow(/not loaded/u);
    expect(() => structuredClone(asset)).toThrow(/not loaded/u);
    await ensureAssetVolumes(asset, [50, 100, 200, 500]);
    expect(source).toHaveBeenCalledTimes(4);
    expect(asset.volumes).toEqual(JSON.parse(payload.json).volumes);
  });
});

it("prepares the selected model at exactly the complete-asset geometry", async () => {
  const { prepareModel } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🧊️spatial/🏭️prepare/🟦️.ts");
  const source = vi.fn(async (_revision, scale) => volumePartOf(payload, scale));
  const asset = indexedAsset({ header, index }, source);
  const full = JSON.parse(payload.json);
  const request = { view: "light-solid", style: "realistic", scale: 100, language: "en", query: { kind: "pose", pose: "stand" }, scales: [100], modes: ["body"] } as const;
  const prepared = await prepareModel(asset, request), reference = await prepareModel(full, request);
  expect(prepared.scenes).toEqual(reference.scenes);
  expect(prepared.meshes).toEqual(reference.meshes);
  expect(source).toHaveBeenCalledOnce();
  expect(source.mock.calls[0]![1]).toBe(100);
}, 90000);

it("hydrates every entitled scale before a complete GLB and preserves decoded scenes", async () => {
  const { exportFigure } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📤️downloads/🟦️.ts");
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const source = vi.fn(async (_revision, scale) => volumePartOf(payload, scale));
  const asset = indexedAsset({ header, index }, source);
  await ensureAssetVolumes(asset, [100]);
  const request = { view: "light-solid", style: "realistic", viewpoint: "elevation", scale: { denominator: 100 }, language: "en" } as const;
  const progress: number[] = [];
  const result = await exportFigure(asset, { kind: "pose", pose: "stand" }, request, "glb", { progress: (done, total) => progress.push(done / total) });
  expect(result.status).toBe("done");
  if (result.status !== "done") throw new Error("Expected GLB");
  const bytes = result.bytes.buffer.slice(result.bytes.byteOffset, result.bytes.byteOffset + result.bytes.byteLength) as ArrayBuffer;
  const gltf = await new GLTFLoader().parseAsync(bytes, "");
  expect(gltf.parser.json.scenes.length).toBeGreaterThanOrEqual(4);
  expect(source).toHaveBeenCalledTimes(4);
  expect(progress).toContain(0.2);
  expect(progress).toEqual([...progress].sort((a, b) => a - b));
}, 90000);

it("cancels the export while its remaining volume parts are loading", async () => {
  const { exportFigure } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📤️downloads/🟦️.ts");
  const source = vi.fn((_revision, scale, control) => {
    if (scale === 100) return Promise.resolve(volumePartOf(payload, scale));
    return new Promise<never>((_resolve, reject) => {
      control?.signal?.addEventListener("abort", () => reject(control.signal.reason), { once: true });
    });
  });
  const asset = indexedAsset({ header, index }, source);
  await ensureAssetVolumes(asset, [100]);
  const signal = new AbortController();
  const request = { view: "light-solid", style: "realistic", viewpoint: "elevation", scale: { denominator: 100 }, language: "en" } as const;
  const writing = exportFigure(asset, { kind: "pose", pose: "stand" }, request, "glb", { signal: signal.signal });
  await vi.waitFor(() => expect(source).toHaveBeenCalledTimes(4));
  signal.abort();
  expect(await writing).toEqual({ status: "cancelled", format: "glb" });
}, 90000);

it("keeps synchronous drawing consumers gated until all volumes arrive", async () => {
  const { render, screen, waitFor, cleanup } = await import("@testing-library/react");
  const { AssetVolumesGate } = await import("../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/⚛️gate/🟦️.tsx");
  const asset = indexedAsset({ header, index }, async (_revision, scale) => volumePartOf(payload, scale));
  const view = render(<AssetVolumesGate asset={asset} scales={[50, 100, 200, 500]} language="en"><span>Complete drawing</span></AssetVolumesGate>);
  expect(screen.queryByText("Complete drawing")).toBeNull();
  await waitFor(() => expect(screen.getByText("Complete drawing")).toBeTruthy());
  expect(asset.volumes).toEqual(JSON.parse(payload.json).volumes);
  view.unmount(); cleanup();
});
