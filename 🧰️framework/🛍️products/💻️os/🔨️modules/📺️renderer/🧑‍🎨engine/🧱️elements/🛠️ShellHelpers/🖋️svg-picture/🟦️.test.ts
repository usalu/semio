import { File } from "node:buffer";
import { afterEach, describe, expect, it, vi } from "vitest";
import { JSDOM } from "jsdom";
import fixture from "./fixtures.json";
import { inspectSvgPictureV1, svgPictureFileV1, svgPicturePortV1 } from "./🟦️.ts";
import { droppedSizeV1 } from "../../🏛️ShellHost/🛬️natural-file-drop/🧩️placement/🟦️.ts";

afterEach(() => vi.unstubAllGlobals());

describe("bounded isolated SVG picture admission", () => {
  const Parser = new JSDOM("").window.DOMParser;
  for (const row of fixture.cases) it(row.id, () => {
    const inspect = () => inspectSvgPictureV1(row.svg, Parser as unknown as typeof DOMParser);
    if (!row.accepted) { expect(inspect).toThrow(); return; }
    expect(inspect()).toMatchObject({ width: row.width, height: row.height });
  });
});

it("only the exact action and boolean capability opt in", () => {
  const app = { commands: [{ id: "importPngFile", args: [{ id: "vectorPicture", schema: { kind: "boolean" } }] }] } as never;
  expect(svgPicturePortV1(app, "importPngFile")).toBe(true);
  expect(svgPicturePortV1(app, "other")).toBe(false);
  expect(svgPicturePortV1({ commands: [{ id: "importPngFile", args: [{ id: "vectorPicture", schema: { kind: "string" } }] }] } as never, "importPngFile")).toBe(false);
});

it("converts an admitted SVG to PNG and rejects external resources before creating a decoder", async () => {
  const dom = new JSDOM("");
  vi.stubGlobal("DOMParser", dom.window.DOMParser); vi.stubGlobal("XMLSerializer", dom.window.XMLSerializer);
  const create = vi.fn(() => "blob:isolated"); const revoke = vi.fn();
  vi.stubGlobal("URL", { createObjectURL: create, revokeObjectURL: revoke });
  const decode = vi.fn(async () => {});
  vi.stubGlobal("Image", class { src = ""; decoding = ""; decode = decode; });
  const draw = vi.fn();
  vi.stubGlobal("OffscreenCanvas", class { constructor(public width: number, public height: number) {} getContext() { return { drawImage: draw }; } async convertToBlob() { return new Blob(["png"], { type: "image/png" }); } });
  const good = new File([fixture.cases[0]!.svg], "shape.svg", { type: "image/svg+xml" });
  const output = await svgPictureFileV1(good, 1_000_000, 100, new AbortController().signal);
  expect([output.name, output.type, draw.mock.calls.length, revoke.mock.calls.length]).toEqual(["shape.png", "image/png", 1, 1]);
  for (const id of ["network", "missing-gradient", "duplicate-gradient", "gradient-chain", "external-paint", "xlink-chain", "fallback-paint"]) {
    const bad = new File([fixture.cases.find(row => row.id === id)!.svg], "remote.svg", { type: "image/svg+xml" });
    await expect(svgPictureFileV1(bad, 1_000_000, 100, new AbortController().signal)).rejects.toThrow("svg-picture.");
  }
  expect(create).toHaveBeenCalledTimes(1);
});

it("does not decode SVG for drop placement or rewrite a PNG", async () => {
  const createBitmap = vi.fn(); vi.stubGlobal("createImageBitmap", createBitmap);
  const svg = new File([fixture.cases[0]!.svg], "shape.svg", { type: "image/svg+xml" });
  expect(await droppedSizeV1(svg)).toEqual({ width: 0, height: 0 });
  expect(createBitmap).not.toHaveBeenCalled();
  const png = new File([new Uint8Array([137,80,78,71,13,10,26,10])], "image.png", { type: "image/png" });
  expect(await svgPictureFileV1(png, 100, 100, new AbortController().signal)).toBe(png);
  const close = vi.fn(); createBitmap.mockResolvedValue({ width: 3, height: 2, close });
  expect(await droppedSizeV1(png)).toEqual({ width: 3, height: 2 }); expect(close).toHaveBeenCalledOnce();
  const jpeg = new File([new Uint8Array([255,216,255,0])], "image.jpg", { type: "image/jpeg" });
  expect(await svgPictureFileV1(jpeg, 100, 100, new AbortController().signal)).toBe(jpeg);
});

it("cancellation after decode closes the object URL without publishing a PNG", async () => {
  const dom = new JSDOM(""); vi.stubGlobal("DOMParser", dom.window.DOMParser); vi.stubGlobal("XMLSerializer", dom.window.XMLSerializer);
  const revoked = vi.fn(); vi.stubGlobal("URL", { createObjectURL: () => "blob:isolated", revokeObjectURL: revoked });
  const controller = new AbortController();
  vi.stubGlobal("Image", class { src = ""; decoding = ""; async decode() { controller.abort(); } });
  const canvas = vi.fn(); vi.stubGlobal("OffscreenCanvas", canvas);
  const file = new File([fixture.cases[0]!.svg], "shape.svg", { type: "image/svg+xml" });
  await expect(svgPictureFileV1(file, 1_000_000, 100, controller.signal)).rejects.toMatchObject({ name: "AbortError" });
  expect(revoked).toHaveBeenCalledOnce(); expect(canvas).not.toHaveBeenCalled();
});
