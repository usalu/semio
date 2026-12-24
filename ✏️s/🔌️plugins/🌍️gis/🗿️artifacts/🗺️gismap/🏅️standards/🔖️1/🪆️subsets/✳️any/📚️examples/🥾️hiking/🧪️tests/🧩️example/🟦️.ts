import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { geoArea, geoLength } from "d3-geo";
import { icon, id, label } from "../../🟦️";
import { collections, containment, decodeFeatures, holesInside, polygon, type Features } from "../../../🧪️support/🟦️";
import { describe, expect, it } from "../../../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";
const here = dirname(fileURLToPath(import.meta.url));
const catalogue = JSON.parse(readFileSync(join(here, "../🧫️fixtures/📇️catalogue/🔣️.json"), "utf8")) as { id: string; label: { en: string; de: string }; icon: string; counts: Record<(typeof collections)[number], number>; contains: Record<string, string[]>; routeMetres: Record<string, number> };
const document = JSON.parse(readFileSync(join(here, "../🧫️fixtures/🪪️document/🔣️.json"), "utf8")) as { features: Features };
const asset = readFileSync(join(here, "../../🖼️assets/🗣️.dsl.semio"), "utf8");
describe("grindelwald-hiking", () => {
  it("matches the neutral catalogue identity and counts", () => {
    expect(JSON.stringify([id, label, icon])).toBe(JSON.stringify([catalogue.id, catalogue.label, catalogue.icon]));
    for (const field of collections) expect(document.features[field].length).toBe(catalogue.counts[field]);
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
  it("routes have the catalogued great-circle lengths", () => {
    for (const route of document.features.routes) {
      const metres = geoLength({ type: "LineString", coordinates: route.data.points! }) * 6_371_008.8;
      expect(Math.abs(metres - catalogue.routeMetres[route.id]!) < 0.5).toBe(true);
    }
  });
});
