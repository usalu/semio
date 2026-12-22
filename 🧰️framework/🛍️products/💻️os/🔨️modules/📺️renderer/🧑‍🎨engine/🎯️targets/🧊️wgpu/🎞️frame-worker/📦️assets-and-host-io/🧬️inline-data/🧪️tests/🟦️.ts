/** 🧪️ Checks bounded inline pages against Node's independent base64 decoder. */
import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import { inlineDataInfo, inlineDataPages, type InlineSource } from "../🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../../../🧊️renderer/🎨️presentation-raster/🌐️native-asset-stream/🧬️data-url/🧪️tests/🔣️.json", import.meta.url), "utf8")) as {
  valid: { uri: string; hex: string }[];
  invalid: string[];
};

const source = (uri: string): InlineSource => {
  const bytes = new TextEncoder().encode(uri);
  return { length: bytes.length, read: (offset, length) => bytes.slice(offset, offset + length) };
};

test("inline data fixture matches independent base64 decoding", () => {
  for (const { uri, hex } of fixture.valid) {
    const input = source(uri);
    const info = inlineDataInfo(input, 1024);
    const bytes = Buffer.concat([...inlineDataPages(input, info, 9)].map((page) => Buffer.from(page)));
    expect(bytes.toString("hex")).toBe(hex);
    expect(bytes).toEqual(Buffer.from(uri.split(",")[1]!, "base64"));
  }
  for (const uri of fixture.invalid) expect(() => [...inlineDataPages(source(uri), inlineDataInfo(source(uri), 1024), 9)]).toThrow();
});

test("large retained sources can be consumed independently and stopped", () => {
  const bytes = Buffer.alloc(60_000, 42);
  const input = source(`data:model/gltf-binary;base64,${bytes.toString("base64")}`);
  const info = inlineDataInfo(input, bytes.length);
  const first = inlineDataPages(input, info, 16_384);
  expect(first.next().value?.length).toBeLessThanOrEqual(16_384);
  first.return(undefined);
  const pages = [...inlineDataPages(input, info, 16_384)];
  expect(pages.map((page) => page.length)).toEqual([16_384, 16_384, 16_384, 10_848]);
  expect(Buffer.concat(pages.map((page) => Buffer.from(page)))).toEqual(bytes);
  const small = source("data:application/octet-stream;base64,QUJDREVGR0hJ");
  expect([...inlineDataPages(small, inlineDataInfo(small, 9), 4)].map((page) => page.length)).toEqual([4, 4, 1]);
  expect(() => inlineDataInfo(input, bytes.length - 1)).toThrow();
});

test("real GLB survives retained source paging byte for byte", () => {
  const expected = readFileSync(new URL("../../../../../../../../../../../🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb", import.meta.url));
  const input = source(`data:model/gltf-binary;base64,${expected.toString("base64")}`);
  expect(input.length).toBeGreaterThan(96 * 1024);
  const pages = [...inlineDataPages(input, inlineDataInfo(input, expected.length), 16_384)];
  expect(pages.length).toBeGreaterThan(1);
  expect(Buffer.concat(pages.map((page) => Buffer.from(page)))).toEqual(expected);
});
