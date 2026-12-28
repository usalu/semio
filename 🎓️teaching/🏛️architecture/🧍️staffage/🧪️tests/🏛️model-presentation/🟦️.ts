/** 🏛️ Material colour in the 3D exports and the choice of the front, the GLB read back by glTF Transform.
 * @see ../../🧫️fixtures/🏛️model-presentation/🔣️.json
 * @see ../../🔨️modules/🧊️volume/🎥️presentation/🟦️.ts */
import { readFileSync } from "node:fs";
import { NodeIO } from "@gltf-transform/core";
import { ALL_EXTENSIONS } from "@gltf-transform/extensions";
import { describe, expect, it } from "vitest";
import { writeGlb } from "../../🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { frontAzimuthDeg } from "../../🔨️modules/🧊️volume/🎥️presentation/🟦️.ts";
import { linearOf } from "../../🔨️modules/🧊️volume/🎨️looks/🟦️.ts";

const data = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🏛️model-presentation/🔣️.json", import.meta.url), "utf8"));

describe("best front", () => {
  for (const c of data.fronts) {
    it(c.name, () => {
      expect(frontAzimuthDeg(c.boxes.map(([x0, y0, z0, x1, y1, z1, glazing]: [number, number, number, number, number, number, boolean]) => ({ min: [x0, y0, z0], max: [x1, y1, z1], glazing })))).toBeCloseTo(c.azimuthDeg, 6);
    });
  }
});

describe("material colour in GLB", () => {
  it("carries colour and opacity into the materials", async () => {
    const [category, slug] = data.asset.split("/");
    const asset = JSON.parse(readFileSync(new URL(`../../🗂️catalog/🏠️${category}/${slug}/🔣️.json`, import.meta.url), "utf8")).asset;
    for (const material of asset.materials) {
      delete material.colour;
      delete material.opacity;
      Object.assign(material, data.finishes[material.id]);
    }
    const bytes = await writeGlb(asset, { pose: asset.presentation.defaultPose, style: "realistic", scales: [data.scale] });
    const document = await new NodeIO().registerExtensions(ALL_EXTENSIONS).readBinary(bytes);
    const painted = document.getRoot().listMaterials().map((m) => ({ colour: m.getBaseColorFactor(), mode: m.getAlphaMode() }));
    for (const { colour, opacity = 1 } of Object.values(data.finishes) as { colour: string; opacity?: number }[]) {
      const wanted = [...linearOf(colour), opacity];
      expect(painted.some((m) => m.colour.every((v, i) => Math.abs(v - wanted[i]!) < 1e-3) && m.mode === (opacity < 1 ? "BLEND" : "OPAQUE")), colour).toBe(true);
    }
  }, 120_000);
});
