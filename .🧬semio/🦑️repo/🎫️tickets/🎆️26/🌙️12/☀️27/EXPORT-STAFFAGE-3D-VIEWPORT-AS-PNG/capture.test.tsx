import { PNG } from "pngjs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { encodeViewportPng } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/📸️capture/🟦️.ts";

const pixels = new Uint8ClampedArray([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255]);
const snapshot = { width: 2, height: 2, pixels };
const bytesOf = (blob: Blob): Promise<Uint8Array> => new Promise((resolve, reject) => {
  const reader = new FileReader();
  reader.onload = () => resolve(new Uint8Array(reader.result as ArrayBuffer));
  reader.onerror = () => reject(reader.error);
  reader.readAsArrayBuffer(blob);
});

afterEach(() => vi.restoreAllMocks());

describe("3D viewport PNG", () => {
  it("preserves top-row-first renderer pixels in an independently decoded PNG", async () => {
    let image!: ImageData;
    const canvas = { width: 0, height: 0, getContext: () => ({ putImageData: (data: ImageData) => { image = data; }, drawImage: vi.fn() }), toBlob: (done: (blob: Blob) => void) => done(new Blob([PNG.sync.write({ width: 2, height: 2, data: Buffer.from(image.data) })], { type: "image/png" })) };
    vi.spyOn(document, "createElement").mockReturnValue(canvas as unknown as HTMLCanvasElement);
    vi.stubGlobal("ImageData", class { data: Uint8ClampedArray; constructor(data: Uint8ClampedArray) { this.data = data; } });
    try {
      const blob = await encodeViewportPng(snapshot);
      expect(image.data).toBe(pixels);
      const decoded = PNG.sync.read(Buffer.from(await bytesOf(blob)));
      expect([decoded.width, decoded.height]).toEqual([2, 2]);
      expect([...decoded.data]).toEqual([...pixels]);
    } finally { vi.unstubAllGlobals(); }
  });

  it("rejects a cancelled encoding instead of delivering a late download", async () => {
    let finish!: (blob: Blob) => void;
    const canvas = { width: 0, height: 0, getContext: () => ({ putImageData: vi.fn(), drawImage: vi.fn() }), toBlob: (done: (blob: Blob) => void) => { finish = done; } };
    vi.spyOn(document, "createElement").mockReturnValue(canvas as unknown as HTMLCanvasElement);
    vi.stubGlobal("ImageData", class {});
    try {
      const controller = new AbortController();
      const pending = encodeViewportPng(snapshot, [], controller.signal);
      controller.abort();
      finish(new Blob(["late"], { type: "image/png" }));
      await expect(pending).rejects.toMatchObject({ name: "AbortError" });
    } finally { vi.unstubAllGlobals(); }
  });

  it("composites visible flow layers over the renderer in their displayed order", async () => {
    let image!: ImageData;
    const calls: unknown[] = [];
    const canvas = { width: 0, height: 0, getContext: () => ({ putImageData: (data: ImageData) => { image = data; }, drawImage: (layer: { rgba: number[] }) => { calls.push(layer); image.data.set(layer.rgba, 0); } }), toBlob: (done: (blob: Blob) => void) => done(new Blob([PNG.sync.write({ width: 2, height: 2, data: Buffer.from(image.data) })], { type: "image/png" })) };
    vi.spyOn(document, "createElement").mockReturnValue(canvas as unknown as HTMLCanvasElement);
    vi.stubGlobal("ImageData", class { data: Uint8ClampedArray; constructor(data: Uint8ClampedArray) { this.data = data.slice(); } });
    try {
      const lower = { rgba: [4, 5, 6, 255] }, upper = { rgba: [7, 8, 9, 255] };
      const blob = await encodeViewportPng(snapshot, [lower, upper] as unknown as HTMLCanvasElement[]);
      const decoded = PNG.sync.read(Buffer.from(await bytesOf(blob)));
      expect(calls).toEqual([lower, upper]);
      expect([...decoded.data.slice(0, 4)]).toEqual(upper.rgba);
      expect([...decoded.data.slice(4)]).toEqual([...pixels.slice(4)]);
    } finally { vi.unstubAllGlobals(); }
  });

  it("rejects missing pixels and a failed PNG encoder", async () => {
    const canvas = { width: 0, height: 0, getContext: () => ({ putImageData: vi.fn(), drawImage: vi.fn() }), toBlob: (done: (blob: Blob | null) => void) => done(null) };
    vi.spyOn(document, "createElement").mockReturnValue(canvas as unknown as HTMLCanvasElement);
    vi.stubGlobal("ImageData", class {});
    try {
      await expect(encodeViewportPng({ width: 2, height: 2, pixels: new Uint8ClampedArray(4) })).rejects.toThrow();
      await expect(encodeViewportPng(snapshot)).rejects.toThrow();
    } finally { vi.unstubAllGlobals(); }
  });
});
