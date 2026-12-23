// @vitest-environment node
import { readFile } from "node:fs/promises";
import { Blob } from "node:buffer";
import { afterEach, describe, expect, it, vi } from "vitest";
import Ajv2020 from "ajv/dist/2020";
import schema from "../🧬️schema/🔣️.json";
import { runMediaFramesV1 } from "../../🟦️.ts";
import cases from "./🔣️.json";
import { probeAviMjpeg, selectAviFrames, runAviMjpegFrames } from "../🟦️.ts";

const u32 = (value: number) => [value & 255, (value >>> 8) & 255, (value >>> 16) & 255, value >>> 24];
const text = (value: string) => [...new TextEncoder().encode(value)];
const chunk = (id: string, value: number[]) => [...text(id), ...u32(value.length), ...value, ...(value.length % 2 ? [0] : [])];
const list = (kind: string, value: number[]) => chunk("LIST", [...text(kind), ...value]);
function fixture(codec = "MJPG", frameKinds: readonly string[] = []) {
  const header = [...text("vids"), ...text(codec), ...Array(12).fill(0), ...u32(1), ...u32(15), ...u32(0), ...u32(5), ...Array(20).fill(0)];
  const format = [...u32(40), ...u32(16), ...u32(12), 1, 0, 24, 0, ...text(codec), ...Array(20).fill(0)];
  const hdrl = list("hdrl", list("strl", [...chunk("strh", header), ...chunk("strf", format)]));
  const frames = Array.from({ length: 5 }, (_, i) => chunk(frameKinds[i] ?? "00dc", [255, 216, i, 255, 217]));
  return new Blob([new Uint8Array(chunk("RIFF", [...text("AVI "), ...hdrl, ...list("movi", frames.flat())]))]);
}

describe("bounded MJPEG AVI", () => {
  it("validates the neutral corpus with the independent schema library", () => {
    const validate = new Ajv2020().compile(schema);
    expect(validate(cases), JSON.stringify(validate.errors)).toBe(true);
  });
  it.each(cases.cases)("samples the language-neutral $id schedule", async row => {
    const track = await probeAviMjpeg(fixture(), new AbortController().signal);
    expect(track).not.toBeNull();
    expect(selectAviFrames(track!, row.stride, row.maximum).map(frame => frame.index)).toEqual(row.expected);
  });
  it("preserves source indices across selected compressed and uncompressed frame chunk identifiers", async () => {
    const track = await probeAviMjpeg(fixture("MJPG", ["00db", "00dc", "00db"]), new AbortController().signal);
    expect(track?.frames.map(frame => frame.index)).toEqual([0, 1, 2, 3, 4]);
    const markers = await Promise.all(track!.frames.map(async frame => new Uint8Array(await track!.source.slice(frame.offset, frame.offset + frame.size).arrayBuffer())[2]));
    expect(markers).toEqual([0, 1, 2, 3, 4]);
    expect(selectAviFrames(track!, 2, 0).map(frame => frame.index)).toEqual([0, 1, 2, 3, 4]);
  });
  it("rejects unsupported codecs and truncated RIFF before dispatch", async () => {
    expect(await probeAviMjpeg(fixture("H264"), new AbortController().signal)).toBeNull();
    expect(await probeAviMjpeg(fixture().slice(0, 30), new AbortController().signal)).toBeNull();
  });
  it("delivers sampled frames in order with provenance and progress", async () => {
    const track = (await probeAviMjpeg(fixture(), new AbortController().signal))!;
    const calls: { action: string; args: Record<string, unknown> }[] = [], progress: number[] = [];
    await runAviMjpegFrames(track, { frameAction: "frame", doneAction: "done", fallbackAction: "fallback", sampleStride: 2, maxFrames: 2, maxLongEdgePx: 320, fpsHint: 0 }, "clip.avi", async (action, args) => { calls.push({ action, args: args ?? {} }); }, { signal: new AbortController().signal, frame: n => progress.push(n) }, async () => ({ dataUrl: "data:image/jpeg;base64,AA==", width: 16, height: 12 }));
    expect(calls.map(call => call.action)).toEqual(["frame", "frame", "done"]);
    expect(calls.slice(0, 2).map(call => call.args.frameIndex)).toEqual([0, 4]);
    expect(calls[2]!.args).toMatchObject({ codec: "mjpeg", frameCount: 5, sampledCount: 2, width: 16, height: 12 });
    expect(progress).toEqual([1, 2]);
  });
  it("stops before the next dispatch on cancellation", async () => {
    const track = (await probeAviMjpeg(fixture(), new AbortController().signal))!, controller = new AbortController(), calls: string[] = [];
    await expect(runAviMjpegFrames(track, { frameAction: "frame", doneAction: "done", fallbackAction: "fallback", sampleStride: 1, maxFrames: 0, maxLongEdgePx: 0, fpsHint: 0 }, "clip.avi", async action => { calls.push(action); controller.abort(); }, { signal: controller.signal, frame: () => {} }, async () => ({ dataUrl: "data:image/jpeg;base64,AA==", width: 16, height: 12 }))).rejects.toBeDefined();
    expect(calls).toEqual(["frame"]);
  });
  it("matches the independent real AVI frame census", async () => {
    const path = new URL("../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧪️tests/🧫️fixtures/🎬️.avi", import.meta.url);
    const bytes = await readFile(path), track = await probeAviMjpeg(new Blob([bytes]), new AbortController().signal);
    expect(track).toMatchObject({ width: 480, height: 432, rate: 15, scale: 1 });
    expect(track?.frames).toHaveLength(45);
    const sharp = (await import("sharp")).default;
    for (const frame of track!.frames) {
      const image = Buffer.from(await track!.source.slice(frame.offset, frame.offset + frame.size).arrayBuffer());
      const decoded = await sharp(image).raw().toBuffer({ resolveWithObject: true });
      expect([decoded.info.width, decoded.info.height]).toEqual([480, 432]);
      expect(decoded.data.length).toBeGreaterThan(0);
    }
  });
});

describe("MJPEG media dispatch", () => {
  afterEach(() => vi.unstubAllGlobals());
  const args = { frameAction: "frame", doneAction: "done", fallbackAction: "fallback", sampleStride: 1, maxFrames: 3, maxLongEdgePx: 320, fpsHint: 0 } as const;
  const app = { actions: [{ id: "importAbort" }] } as unknown as Parameters<typeof runMediaFramesV1>[3];
  function canvas() {
    vi.stubGlobal("document", { createElement: () => ({ width: 0, height: 0, getContext: () => ({ drawImage() {} }), toDataURL: () => "data:image/jpeg;base64,AA==" }) });
  }
  it("scans and decodes a selected Blob without reading the whole source", async () => {
    canvas(); vi.stubGlobal("createImageBitmap", vi.fn().mockResolvedValue({ width: 16, height: 12, close() {} }));
    const original = fixture(), wholeRead = vi.fn(() => { throw Error("whole source read"); });
    const source = { size: original.size, slice: original.slice.bind(original), arrayBuffer: wholeRead } as unknown as globalThis.Blob;
    const calls: string[] = [];
    const result = await runMediaFramesV1(args, { blob: source, name: "clip.avi" }, async action => { calls.push(action); }, app, new AbortController().signal);
    expect(result).toBe("done"); expect(wholeRead).not.toHaveBeenCalled(); expect(calls).toEqual(["frame", "frame", "frame", "done"]);
  });
  it("keeps the existing raw fallback for an unsupported video", async () => {
    vi.stubGlobal("window", {});
    const video = { readyState: 1, duration: 1, videoWidth: 16, videoHeight: 16, muted: false, playsInline: false, src: "", removeAttribute() {}, load() {}, set currentTime(_value: number) { throw Error("unsupported"); } } as unknown as HTMLVideoElement;
    const calls: { action: string; args: Record<string, unknown> }[] = [];
    const log = vi.spyOn(console, "warn").mockImplementation(() => {});
    try {
      const result = await runMediaFramesV1(args, { bytes: new Uint8Array([1, 2, 3]), name: "other.mp4" }, async (action, data) => { calls.push({ action, args: data ?? {} }); }, app, new AbortController().signal, undefined, () => video);
      expect(result).toBe("done");
      expect(calls).toEqual([{ action: "fallback", args: { name: "other.mp4", payload: "data:video/mp4;base64,AQID", chunk: 0, chunkCount: 1 } }]);
    } finally { log.mockRestore(); }
  });
  it("routes valid AVI through real frame and done actions without raw fallback", async () => {
    canvas(); vi.stubGlobal("createImageBitmap", vi.fn().mockResolvedValue({ width: 16, height: 12, close() {} }));
    const calls: string[] = [], progress: number[] = [];
    const result = await runMediaFramesV1(args, { bytes: new Uint8Array(await fixture().arrayBuffer()), name: "clip.avi" }, async action => { calls.push(action); }, app, new AbortController().signal, count => progress.push(count));
    expect(result).toBe("done");
    expect(calls).toEqual(["frame", "frame", "frame", "done"]);
    expect(progress).toEqual([1, 2, 3]);
  });
  it("aborts a partially delivered AVI on cancellation", async () => {
    canvas(); vi.stubGlobal("createImageBitmap", vi.fn().mockResolvedValue({ width: 16, height: 12, close() {} }));
    const controller = new AbortController(), calls: string[] = [];
    const result = await runMediaFramesV1(args, { bytes: new Uint8Array(await fixture().arrayBuffer()), name: "clip.avi" }, async action => { calls.push(action); if (action === "frame") controller.abort(); }, app, controller.signal);
    expect(result).toBe("cancelled"); expect(calls).toEqual(["frame", "importAbort"]);
  });
  it("aborts a partial AVI decode failure without starting a second raw import", async () => {
    canvas(); vi.stubGlobal("createImageBitmap", vi.fn().mockResolvedValueOnce({ width: 16, height: 12, close() {} }).mockRejectedValueOnce(Error("decode failed")));
    const calls: string[] = [];
    await expect(runMediaFramesV1(args, { bytes: new Uint8Array(await fixture().arrayBuffer()), name: "clip.avi" }, async action => { calls.push(action); }, app, new AbortController().signal)).rejects.toThrow("decode failed");
    expect(calls).toEqual(["frame", "importAbort"]);
  });
});
