import { expect, test } from "bun:test";
import { canvasMetaV1, canvasMetaValueV1 } from "./🟦️.ts";

test("metadata reads only meta layers and tolerates malformed scenes", () => {
  const layers = JSON.stringify([{ role: "paint", cursors: [1] }, { role: "meta", utility: "pen" }, { role: "meta", cursors: [2] }]);
  expect(canvasMetaV1(layers)).toHaveLength(2);
  expect(canvasMetaValueV1(layers, "cursors")).toEqual([2]);
  expect(canvasMetaV1("invalid")).toEqual([]);
  expect(canvasMetaV1("{}" )).toEqual([]);
});
