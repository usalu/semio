/** 🔁️ Third-party readers (ajv, d3-dsv, the jsdom XML parser) validate the map file exchange fixture. */
import Ajv from "ajv";
import { csvParse } from "d3-dsv";
import { JSDOM } from "jsdom";
import { describe, expect, it } from "vitest";
import fixture from "./🧫️fixtures/🔣️.json";

type Family = "positions" | "routes" | "regions";
type Raw = { family: Family; id: string };

const families: Family[] = ["positions", "routes", "regions"];
const features = (family: Family): { id: string }[] => fixture.map[family];
const geoJson = new Ajv().compile({
  oneOf: [
    { type: "object", required: ["type", "features"], properties: { type: { const: "FeatureCollection" }, features: { type: "array" } } },
    { type: "object", required: ["type", "geometry", "properties"], properties: { type: { const: "Feature" } } },
  ],
});
const xml = (source: string) => new JSDOM(source, { contentType: "application/xml" }).window.document;
const readers: Record<string, (source: string) => Raw[]> = {
  geojson: (source) => {
    const document = JSON.parse(source);
    expect(geoJson(document)).toBe(true);
    const kinds: Record<string, Family> = { Point: "positions", LineString: "routes", Polygon: "regions" };
    return (document.features as { id?: string; geometry: { type: string } }[]).map((feature, index) => ({ family: kinds[feature.geometry.type]!, id: feature.id ?? `feature-${index}` }));
  },
  gpx: (source) => Array.from(xml(source).documentElement.children).map((element, index) => ({ family: element.tagName === "wpt" ? "positions" : "routes", id: `feature-${index}` })),
  kml: (source) => Array.from(xml(source).getElementsByTagName("Placemark")).map((element, index) => ({ family: element.getElementsByTagName("Polygon").length ? "regions" : "positions", id: element.getAttribute("id") ?? `feature-${index}` })),
  csv: (source) => csvParse(source).map((row, index) => ({ family: row.wkt?.startsWith("LINESTRING") ? "routes" : row.wkt?.startsWith("POLYGON") ? "regions" : "positions", id: row.id || `feature-${index}` })),
};
const claim = (taken: Set<string>, id: string) => {
  let unique = id;
  for (let suffix = 1; taken.has(unique); suffix += 1) unique = `${id}#${suffix}`;
  taken.add(unique);
  return unique;
};
const extension = (name: string) => name.split(".").pop()!.toLowerCase();

describe("gismap file import", () => {
  for (const vector of fixture.import) {
    it(`adds ${vector.name} under ids that collide with nothing`, () => {
      const taken = new Set(families.flatMap((family) => features(family).map((feature) => feature.id)));
      const read = readers[extension(vector.name)]!(vector.source);
      const own = new Map(families.map((family) => [family, new Set<string>()]));
      const parsed = read.map(({ family, id }) => ({ family, id: claim(own.get(family)!, id) }));
      const added = Object.fromEntries(families.map((family) => [family, parsed.filter((feature) => feature.family === family).map((feature) => claim(taken, feature.id))]));
      expect(added).toEqual(vector.added);
    });
  }

  it("places the refused feature count above the shared limit and every accepted file below the byte limit", () => {
    const many = fixture.refused.find((vector) => vector.code === "gis.map.import.features")!;
    expect(csvParse(many.source + many.row!.repeat(many.repeat!))).toHaveLength(fixture.limits.maximumFeatures + 1);
    for (const vector of fixture.import) expect(new TextEncoder().encode(vector.source).length).toBeLessThanOrEqual(fixture.limits.maximumFileBytes);
  });
});

describe("gismap file export", () => {
  it("expects the CSV file a third-party reader resolves back to the exported map", () => {
    const rows = csvParse(fixture.export.find((vector) => vector.format === "csv")!.text!);
    const all = families.flatMap(features);
    expect(rows.map((row) => row.id)).toEqual(all.map((feature) => feature.id));
    for (const [index, feature] of fixture.map.positions.entries()) expect([Number(rows[index]!.lon), Number(rows[index]!.lat), rows[index]!.name]).toEqual([feature.data.lon, feature.data.lat, feature.data.name]);
  });
});
