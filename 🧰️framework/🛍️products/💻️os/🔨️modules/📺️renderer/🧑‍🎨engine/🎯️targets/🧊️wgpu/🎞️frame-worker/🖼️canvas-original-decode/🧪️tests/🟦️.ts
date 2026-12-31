import { Blob as NodeBlob } from "node:buffer";
import { afterEach, describe, it, expect, vi } from "vitest";
import type { ReferenceImageDimensions } from "../../../🖼️reference-image-decode/🟦️.ts";
import fixture from "../🔣️.json";
const h = vi.hoisted(() => ({ close: vi.fn(), decode: vi.fn() }));
vi.mock("../../🧵️state/🟦️.ts",()=>({closed:false,closing:false,failed:false}));
vi.mock("../../⏱️steps-and-reporting/🟦️.ts",()=>({macrotask:async()=>{},monitoredSuspension:async(_label:string,run:()=>Promise<unknown>)=>run()}));
vi.mock("../../🖼️page-image-decode/🟦️.ts",()=>({requestPageCanvasOriginalDecode:async()=>{throw Error("unused")}}));
vi.mock(import("../../../🖼️reference-image-decode/🟦️.ts"), async original => ({
  ...await original(),
  decodeReferenceImage: async (_source: Blob, dimensions: ReferenceImageDimensions) => {
    h.decode(dimensions);
    return { width: dimensions.width, height: dimensions.height, close: h.close } as ImageBitmap;
  },
  referenceImageBitmapForStage: async (_mode, run) => run(),
}));
import {rasterizeCanvasOriginal} from "../🟦️.ts";
afterEach(() => {
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

describe("scoped browser canvas decoder", () => {
  it.each(fixture.formats)("borrows the bounded $name source and retires its bitmap", async row => {
    const source = Uint8Array.from(Buffer.from(row.hex, "hex"));
    const pngSignature = Uint8Array.of(137, 80, 78, 71);
    const drawImage = vi.fn();
    vi.stubGlobal("OffscreenCanvas", class {
      getContext() { return { drawImage }; }
      async convertToBlob() { return new NodeBlob([pngSignature], { type: "image/png" }); }
    });
    const read = vi.fn((offset: number) => source.slice(offset, offset + fixture.pageBytes));
    const result = await rasterizeCanvasOriginal(source.length, read, new Promise(() => {}));
    expect(result).toEqual(pngSignature);
    expect(read.mock.calls).toEqual([[0]]);
    expect(h.decode).toHaveBeenCalledWith({ width: row.width, height: row.height, mediaType: row.mediaType, orientation: 1 });
    expect(drawImage).toHaveBeenCalledTimes(1);
    expect(h.close).toHaveBeenCalledTimes(1);
  });

  it("refuses oversized source before reading", async () => {
    const read = vi.fn(() => new Uint8Array());
    await expect(rasterizeCanvasOriginal(fixture.sourceBytes + 1, read, new Promise(() => {}))).rejects.toThrow();
    expect(read).not.toHaveBeenCalled();
  });
});
