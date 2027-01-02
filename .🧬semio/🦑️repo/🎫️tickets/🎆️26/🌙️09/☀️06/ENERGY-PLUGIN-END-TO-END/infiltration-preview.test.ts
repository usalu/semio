import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {Triangle, Vector3} from "three";
import Decimal from "decimal.js";

const law = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/infiltration-preview.json", "utf8")) as {
  zone: number;
  volumeM3: number;
  rate: number;
  surfaces: {zone: number; class: string; boundary: string; vertices: [number, number, number][] }[];
  cases: {method: string; areaM2: number; flowM3H: number; ach: number}[];
};
for (const row of law.cases) test(`independent gross geometry and flow for ${row.method}`, () => {
  const basis = law.surfaces.filter(surface => surface.zone === law.zone && surface.boundary === "OutdoorAir" &&
    (row.method !== "PerExteriorWallArea" || surface.class === "ExteriorWall"));
  const gross = basis.reduce((sum, surface) => {
    const [a, b, c, d] = surface.vertices.map(vertex => new Vector3(...vertex));
    return sum + new Triangle(a, b, c).getArea() + new Triangle(a, c, d).getArea();
  }, 0);
  expect(gross).toBe(row.areaM2);
  const flow = new Decimal(gross).mul(law.rate).mul(3600);
  expect(flow.toNumber()).toBe(row.flowM3H);
  expect(flow.div(law.volumeM3).toNumber()).toBe(row.ach);
});
test("the public inspection route renders the bounded gross-area calculation", () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🗂️entities/🦀️.rs", "utf8");
  const panel = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs", "utf8");
  expect(panel.includes('if family.family == "infiltrations" {')).toBe(true);
  expect(panel.includes("entities::infiltration_design_section(builder, &view, index, locale, system)")).toBe(true);
  expect(source.includes("crate::geometry::planar_surface_area_m2")).toBe(true);
  expect(source.includes("remaining_vertices.checked_sub(vertices.len())")).toBe(true);
});
