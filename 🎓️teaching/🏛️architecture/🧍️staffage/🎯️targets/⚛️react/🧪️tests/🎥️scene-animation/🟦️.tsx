import { unzipSync, strFromU8 } from "fflate";
import { describe, expect, it, vi } from "vitest";
import { TRACK_DEFAULTS } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { compositionFrame, exportPlanarAnimation, fixedComposition } from "../../🔨️modules/🧪️playground/📤️export/🎞️animation/🟦️.ts";
import { sampleFigure } from "../🧰️support/🧰️.ts";

const placement = { ...TRACK_DEFAULTS, id: "one", asset: sampleFigure.id, xM: 1, zM: 0, yawDeg: 0, pick: { kind: "clip" as const, clip: "walk" }, offsetS: 0, mirrored: false, phases: [{ at: 0.5, clip: "idle-breathing" }], path: [{ xM: 5, zM: 0 }], durationS: 4 };
const job = { placements: [placement], assets: new Map([[sampleFigure.id, sampleFigure]]), scale: 100, view: "light-line" as const, viewpoint: "plan" as const, background: "paper" as const, lengthM: 10, depthM: 4, language: "en" as const, timeS: 1, timelineS: 4, title: "Playground" };
const bytesOf = (blob: Blob): Promise<Uint8Array> => new Promise((resolve, reject) => { const reader = new FileReader(); reader.onerror = () => reject(reader.error); reader.onload = () => resolve(new Uint8Array(reader.result as ArrayBuffer)); reader.readAsArrayBuffer(blob); });

describe("planar animated scene export", () => {
  it("uses fixed framing and puts absolute timeline samples in the PNG manifest", async () => {
    const frames: string[] = [];
    const result = await exportPlanarAnimation(job, "png-sequence", { fps: 2, pixelsPerMm: 2, startS: 1, endS: 3, rasterise: async (svg) => { frames.push(svg); return new Uint8Array([137, 80, 78, 71]); } });
    expect(result.frames).toBe(4);
    expect(new Set(frames.map((frame) => JSON.stringify(compositionFrame(frame)))).size).toBe(1);
    expect(new Set(frames).size).toBeGreaterThan(1);
    const zip = unzipSync(await bytesOf(result.blob));
    const manifest = JSON.parse(strFromU8(zip["manifest.json"]!));
    expect(manifest.frames.map((frame: { timeS: number }) => frame.timeS)).toEqual([1, 1.5, 2, 2.5]);
    expect(Object.keys(zip).filter((name) => name.endsWith(".png"))).toHaveLength(4);
  });
  it("aligns a differing page to the common ground", () => {
    const svg = '<svg width="10mm" height="8mm" viewBox="0 0 10 8"><line id="ground" x1="0" y1="3" x2="10" y2="3"/></svg>';
    expect(fixedComposition(svg, { widthMm: 10, heightMm: 12, groundMm: 5 })).toContain('translate(0 2)');
  });
  it("writes a real MP4 when the browser recorder has no MP4 codec", async () => {
    const original = document.createElement.bind(document);
    vi.stubGlobal("MediaRecorder", undefined);
    vi.stubGlobal("createImageBitmap", async () => ({ close() {} }));
    const spy = vi.spyOn(document, "createElement").mockImplementation(((name: string) => {
      if (name !== "canvas") return original(name);
      const canvas = { width: 0, height: 0, getContext: () => ({ clearRect() {}, drawImage() {}, getImageData: () => ({ data: new Uint8ClampedArray(canvas.width * canvas.height * 4), width: canvas.width, height: canvas.height }) }) };
      return canvas;
    }) as typeof document.createElement);
    try {
      const result = await exportPlanarAnimation(job, "mp4", { fps: 1, pixelsPerMm: 0.25, endS: 2, rasterise: async () => new Uint8Array([1]) });
      const bytes = await bytesOf(result.blob);
      expect(new TextDecoder().decode(bytes.slice(4, 8))).toBe("ftyp");
      expect(result.blob.type).toBe("video/mp4");
    } finally { spy.mockRestore(); vi.unstubAllGlobals(); }
  });
  it("delivers frames to a video recorder and honours cancellation", async () => {
    let received = 0;
    const result = await exportPlanarAnimation(job, "webm", { fps: 2, pixelsPerMm: 1, endS: 2, rasterise: async () => new Uint8Array([1]), record: async (frames, _size, _fps, mime) => { for await (const _frame of frames) received++; return { bytes: new Uint8Array([1, 2]), mime }; } });
    expect(received).toBe(2);
    expect(result.blob.type).toBe("video/webm");
    const controller = new AbortController(); controller.abort();
    await expect(exportPlanarAnimation(job, "png-sequence", { fps: 2, pixelsPerMm: 1, endS: 2, control: { signal: controller.signal } })).rejects.toMatchObject({ name: "AbortError" });
  });
});
