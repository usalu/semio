import { expect, test } from "bun:test";
import Ajv from "ajv";
import Decimal from "decimal.js";
import { readFileSync } from "node:fs";
import { designFlow } from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔄️air_exchange/🌬️design-flow/design-flow";
import cases from "./wall-subset.cases.json";
import schema from "./wall-subset.schema.json";

test("wall-only zone subset and negative matrix", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const c of cases) {
    const surfaces = c.zones.flatMap(zone => zone.surfaces);
    const valid = ["Zone", "ZoneList"].includes(c.target) && c.membersResolved && c.identityExact && c.scheduleExact &&
      c.rate !== null && Number.isFinite(c.rate) && c.rate >= 0 &&
      JSON.stringify(c.coefficients) === "[1,0,0,0]" &&
      surfaces.every(surface => surface.complete && surface.opening <= surface.gross && ["Outdoors", "Ground", "Surface", "Adiabatic"].includes(surface.boundary));
    expect(valid ? "support" : "notice").toBe(c.decision);
    if (!valid || c.rate === null) continue;
    for (const [i, zone] of c.zones.entries()) {
      const wall = zone.surfaces.filter(surface => surface.kind === "Wall" && surface.boundary === "Outdoors")
        .reduce((sum, surface) => sum.plus(surface.gross), new Decimal(0));
      const reference = wall.mul(c.rate).toNumber();
      const calculated = designFlow({ method: "Flow/ExteriorWallArea", magnitude: c.rate,
        geometry: { volumeM3: 1, floorAreaM2: 1, exteriorAreaM2: 1, exteriorWallAreaM2: wall.toNumber() },
        schedule: 1, deltaT: 0, windMps: 0, coefficients: c.coefficients });
      expect(calculated.ok && calculated.flowM3s).toBeCloseTo(reference, 12);
      expect(reference).toBeCloseTo(c.expected[i], 12);
    }
  }
});

test("the mounted codec keeps the wall basis and verifies targets before admission", () => {
  const path = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs";
  const source = readFileSync(path, "utf8");
  expect(source.includes('"Flow/ExteriorArea" | "Flow/ExteriorWallArea"')).toBe(false);
  expect(source.includes('"epjson.infiltration.method-unsupported"')).toBe(true);
  expect(source).toContain("InfiltrationMethod::PerExteriorWallArea");
  expect(source).toContain("exchange.supports_conditions");
  expect(source).toContain("exchange.resolve");
});
