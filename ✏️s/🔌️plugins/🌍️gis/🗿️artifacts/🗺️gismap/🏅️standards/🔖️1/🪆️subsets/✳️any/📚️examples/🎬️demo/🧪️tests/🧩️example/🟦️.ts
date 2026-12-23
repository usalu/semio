import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { geoArea } from "d3-geo";
import { icon, id, label } from "../../🟦️";
import { containment, decodeFeatures, holesInside, polygon, type Features } from "../../../🧪️support/🟦️";
import { describe, expect, it } from "../../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
const here = dirname(fileURLToPath(import.meta.url));
const catalogue = JSON.parse(readFileSync(join(here, "../🧫️fixtures/📇️catalogue/🔣️.json"), "utf8")) as { id: string; label: { en: string; de: string }; icon: string; counts: Record<"positions" | "routes" | "regions", number>; contains: Record<string, string[]> };
const document = JSON.parse(readFileSync(join(here, "../🧫️fixtures/🪪️document/🔣️.json"), "utf8")) as { features: Features };
const asset = readFileSync(join(here, "../../../../🖼️assets/🎬️demo/🗣️.dsl.semio"), "utf8");
describe("demo", () => {
  it("matches the neutral catalogue identity", () => {
    expect(JSON.stringify([id, label, icon])).toBe(JSON.stringify([catalogue.id, catalogue.label, catalogue.icon]));
  });
  it("ships the features of the neutral document", () => {
    for (const field of ["positions", "routes", "regions"] as const) {
      const row = asset.split("\n").find((line) => line.startsWith(`${field}=`)) ?? "";
      const ids = [...row.matchAll(/\{ id="([^"]+)"/g)].map((match) => match[1]);
      expect(JSON.stringify(ids)).toBe(JSON.stringify(document.features[field].map((feature) => feature.id)));
      expect(ids.length).toBe(catalogue.counts[field]);
    }
  });
  it("decodes to the neutral document", () => {
    expect(JSON.stringify(decodeFeatures(asset))).toBe(JSON.stringify(document.features));
  });
  it("draws regions that d3-geo accepts and that contain the catalogued positions", () => {
    expect(JSON.stringify(containment(document.features))).toBe(JSON.stringify(catalogue.contains));
    for (const region of document.features.regions) {
      expect(holesInside(region)).toBe(true);
      expect(geoArea(polygon(region)) < 2 * Math.PI).toBe(true);
    }
  });
});
