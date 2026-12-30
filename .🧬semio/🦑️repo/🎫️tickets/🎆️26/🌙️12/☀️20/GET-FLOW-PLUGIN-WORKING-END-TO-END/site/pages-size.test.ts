import { expect, test } from "bun:test";
import { checkPagesSizeV1 } from "./pages-size.ts";

test("Git and Pages byte boundaries are inclusive", () => {
  const maxFile = 100_000_000;
  expect(checkPagesSizeV1([{ path: "a", bytes: maxFile }], 0).ok).toBe(true);
  expect(checkPagesSizeV1([{ path: "a", bytes: maxFile + 1 }], 0).oversize).toEqual(["a"]);
  const files = Array.from({ length: 10 }, (_, i) => ({ path: String(i), bytes: 100_000_000 }));
  expect(checkPagesSizeV1(files, 0).ok).toBe(true);
  expect(checkPagesSizeV1(files, 1).ok).toBe(false);
  expect(() => checkPagesSizeV1([{ path: "bad", bytes: -1 }], 0)).toThrow();
});
