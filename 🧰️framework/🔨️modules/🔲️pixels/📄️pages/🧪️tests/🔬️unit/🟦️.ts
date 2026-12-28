/** 🧪️ Pages against one typed array. */
import { expect, test } from "bun:test";
import { PAGE_BYTES, Pages } from "../../🟦️";

test("paged samples behave like one array", () => {
  const expected = new Uint32Array((PAGE_BYTES / 4) * 2 + 5).map((_, i) => i);
  const pages = new Pages(Uint32Array, expected.length);
  expect(pages.demand()).toBe(PAGE_BYTES);
  while (!pages.grow()) {}
  expect([pages.held.length, pages.demand()]).toEqual([3, 0]);
  for (let i = 0; i < expected.length; i++) pages.set(i, expected[i]!);
  expect(Buffer.from(pages.toArray().buffer).equals(Buffer.from(expected.buffer))).toBe(true);
  const across = new Uint32Array(6);
  pages.read(PAGE_BYTES / 4 - 3, across);
  expect([...across]).toEqual([...expected.subarray(PAGE_BYTES / 4 - 3, PAGE_BYTES / 4 + 3)]);
  pages.read(-2, across);
  expect([...across]).toEqual([0, 0, 0, 1, 2, 3]);
  expect(pages.popFront()!.length).toBe(PAGE_BYTES / 4);
  expect(pages.get(PAGE_BYTES / 4)).toBe(PAGE_BYTES / 4);
});
