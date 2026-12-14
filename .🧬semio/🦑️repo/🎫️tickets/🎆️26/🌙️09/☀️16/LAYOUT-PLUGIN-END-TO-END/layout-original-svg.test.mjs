import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { exactOriginalSvgImage } from "./media-oracles.mjs";

const source = { bytes: Buffer.from([0, 1, 2, 3]), mime: "image/png" };
const cases = JSON.parse(readFileSync(new URL("./layout-original-svg-cases.json", import.meta.url), "utf8"));
for (const row of cases) test(row.name, () => {
  if (row.accepted) {
    assert.deepEqual(exactOriginalSvgImage(row.images, source), { width: 40, height: 20 });
  } else {
    assert.throws(() => exactOriginalSvgImage(row.images, source), /exact painted SVG Original/);
  }
});
