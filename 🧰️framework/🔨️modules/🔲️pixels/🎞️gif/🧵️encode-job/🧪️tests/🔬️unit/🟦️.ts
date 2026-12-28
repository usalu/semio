/** 🧪️ The shared files are reproduced byte for byte and sharp (libvips) decodes every one to the indexed colours. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🔣️.json";
import { GIF_WRITE_BUFFERS, encodeGif, GifEncodeJob, GifLzwEncoder, lzwEncode } from "../../🟦️";
import { Pages } from "../../../../📄️pages/🟦️";

function image(row: (typeof fixture.cases)[number]) {
  const palette = new Uint8Array(row.entries * 3).map((_, i) => (i * 37 + 11) % 256);
  let state = 0x9e3779b9;
  const indices = new Uint8Array(row.width * row.height).map((_, i) => {
    if (row.rule !== "noise") return row.rule === "solid" ? 0 : (i + Math.floor(i / row.width)) % row.entries;
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    state >>>= 0;
    return state % row.entries;
  });
  return { width: row.width, height: row.height, palette, indices: Pages.from(Uint8Array, indices), transparentIndex: row.transparentIndex, exact: true };
}

const hex = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const fnv1a = (bytes: Uint8Array) => bytes.reduce((hash, byte) => Math.imul(hash ^ byte, 16777619) >>> 0, 2166136261);

function lzwSource({ rule, length, minimumCodeSize }: (typeof fixture.lzw)[number]): Uint8Array {
  let state = 0x9e3779b9;
  return new Uint8Array(length).map((_, i) => {
    if (rule !== "noise") return rule === "solid" ? 0 : i % 2;
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    state >>>= 0;
    return state % (1 << minimumCodeSize);
  });
}

describe("gif writer", () => {
  test("shared files, decoded exactly by sharp", async () => {
    for (const row of fixture.cases) {
      const source = image(row);
      const indices = source.indices.toArray();
      const file = encodeGif(source);
      expect(hex(file)).toBe(row.hex);
      const decoded = await sharp(file, { failOn: "warning" }).ensureAlpha().raw().toBuffer();
      indices.forEach((index, i) => {
        const clear = index === row.transparentIndex;
        expect(decoded[i * 4 + 3]).toBe(clear ? 0 : 255);
        if (!clear) expect([...decoded.subarray(i * 4, i * 4 + 3)]).toEqual([...source.palette.subarray(index * 3, index * 3 + 3)]);
      });
    }
  });

  test("small quanta, cancel and refusals", () => {
    for (const row of fixture.cases) {
      const job = new GifEncodeJob(image(row));
      while (!job.advance(3).done) expect(job.progress().completed).toBeLessThanOrEqual(job.progress().total);
      expect(hex(job.takePage()!)).toBe(row.hex);
      expect(job.takePage()).toBeNull();
    }
    const job = new GifEncodeJob(image(fixture.cases[1]!));
    job.advance(3);
    job.cancel();
    while (!job.released()) job.advance(Infinity);
    expect(job.advance(Infinity).done).toBe(false);
    expect(job.takePage()).toBeNull();
    const small = () => image(fixture.cases[1]!);
    expect(() => new GifEncodeJob({ ...small(), width: 0 })).toThrow("extent");
    expect(() => new GifEncodeJob({ ...small(), indices: Pages.from(Uint8Array, [0]) })).toThrow("indexLength");
    expect(() => new GifEncodeJob({ ...small(), palette: new Uint8Array(0) })).toThrow("palette");
    expect(() => encodeGif({ ...small(), indices: Pages.from(Uint8Array, new Uint8Array(35).fill(200)) })).toThrow("index");
  });

  test("indices across a sample page", () => {
    for (const row of fixture.pages) {
      const file = encodeGif(image(row));
      expect([file.length, fnv1a(file)]).toEqual([row.bytes, row.fnv1a]);
    }
  });

  test("code streams over every code size, full table and last growth, in any quantum and decoded by sharp", async () => {
    for (const row of fixture.lzw) {
      const indices = lzwSource(row);
      const stream = lzwEncode(indices, row.minimumCodeSize);
      expect([stream.length, fnv1a(stream)]).toEqual([row.bytes, row.fnv1a]);
      const chunks: number[] = [];
      const lzw = new GifLzwEncoder(row.minimumCodeSize);
      for (let at = 0; at < indices.length; at += 97) lzw.feed(indices.subarray(at, at + 97), byte => chunks.push(byte));
      lzw.finish(byte => chunks.push(byte));
      expect(hex(Uint8Array.from(chunks))).toBe(hex(stream));
      if (!row.length) continue;
      const palette = new Uint8Array((1 << row.minimumCodeSize) * 3).map((_, i) => (i * 37 + 11) % 256);
      const decoded = await sharp(encodeGif({ width: row.length, height: 1, palette, indices: Pages.from(Uint8Array, indices), transparentIndex: null, exact: true }), { failOn: "warning" }).removeAlpha().raw().toBuffer();
      expect(Buffer.from(Array.from(indices).flatMap(index => [...palette.subarray(index * 3, index * 3 + 3)])).equals(decoded)).toBe(true);
    }
  });

  test("no buffer above one mebibyte", () => {
    expect<Record<string, number>>({ ...GIF_WRITE_BUFFERS }).toEqual(fixture.buffers);
    for (const bytes of Object.values(fixture.buffers)) expect(bytes).toBeLessThanOrEqual(1 << 20);
  });
});
