import { test } from "node:test";
import assert from "node:assert/strict";
import { pointQualityCounts } from "./📜️point-quality.mjs";

test("quality bins account for the complete published sparse cloud in both locales", () => {
  assert.deepEqual(pointQualityCounts("Reprojection error: blue below 0.5 px (1), light blue 0.5 to 1 px (2), orange 1 to 2 px (3), red 2 px or more (4).", 10, "error"), [1,2,3,4]);
  assert.deepEqual(pointQualityCounts("Bilder je Punkt: blau ab 6 (1), hellblau 4 oder 5 (2), orange 3 (3), rot höchstens 2 (4).", 10, "views"), [1,2,3,4]);
  for (const [legend, sparse, kind] of [["Reprojection error: (1) (2) (3) (4)", 11, "error"], ["Reprojection error: (1) (2) (3)", 6, "error"], ["Point colours appear once you run the reconstruction.", 10, "error"], ["Pictures per point: (0) (0) (0) (0)", 0, "views"], ["Pictures per point: (1048577) (0) (0) (0)", 1048577, "views"]]) assert.throws(() => pointQualityCounts(legend, sparse, kind));
});
