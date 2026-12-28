import { expect, test } from "bun:test";
import fixture from "./🔣️.json";
import { createBlobPageAccumulator, BLOB_ACCUMULATOR_PAGE_BYTES } from "../🟦️.ts";

test("immutable pages split oversized chunks and preserve copied bytes", async () => {
  const NativeBlob = globalThis.Blob, pages: number[] = [];
  globalThis.Blob = class extends NativeBlob { constructor(parts?: BlobPart[], options?: BlobPropertyBag) { super(parts, options); pages.push(this.size); } } as typeof Blob;
  try {
    expect(BLOB_ACCUMULATOR_PAGE_BYTES).toBe(fixture.pageBytes);
    const accumulator = createBlobPageAccumulator(), inputs = fixture.chunkLengths.map((length, index) => Uint8Array.from({ length }, (_, at) => (at + index) % fixture.patternModulo));
    const expected = Buffer.concat(inputs.map(bytes => Buffer.from(bytes)));
    for (const input of inputs) { accumulator.write(input); input.fill(0); }
    const blob = accumulator.finish("application/octet-stream");
    expect(pages).toEqual([...fixture.expectedPageLengths, expected.length]);
    expect(blob.type).toBe("application/octet-stream");
    expect(Buffer.from(await blob.arrayBuffer())).toEqual(expected);
    expect(() => accumulator.write(Uint8Array.of(1))).toThrow();
    expect(() => accumulator.finish("x")).toThrow();
    const discarded = createBlobPageAccumulator(); discarded.write(Uint8Array.of(1)); discarded.discard();
    expect(() => discarded.finish("x")).toThrow();
  } finally { globalThis.Blob = NativeBlob; }
});
