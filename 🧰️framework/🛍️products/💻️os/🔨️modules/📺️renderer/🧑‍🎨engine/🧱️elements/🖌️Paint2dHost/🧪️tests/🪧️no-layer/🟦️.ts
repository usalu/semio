/** 🪧️ The notice of a paint surface without a pixel layer, over `🧫️fixtures/🪧️no-layer`, checked against its schema of allowed notices by Ajv. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, it } from "vitest";
import { noPixelLayerNoticeV1, PAINT2D_NO_LAYER_LABELS } from "../../✍️editing/🪧️no-layer/🟦️.tsx";

const fixture = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../🧫️fixtures/🪧️no-layer/🔣️.json"), "utf8"));

describe("🪧️ no pixel layer", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      expect(noPixelLayerNoticeV1(row)).toBe(row.notice);
      expect(new Ajv2020().validate({ enum: ["empty", "unselected", null] }, row.notice)).toBe(true);
    });
  }

  it("speaks every language completely", () => {
    for (const labels of Object.values(PAINT2D_NO_LAYER_LABELS)) expect(Object.keys(labels).sort()).toEqual(["add", "empty", "unselected"]);
  });
});
