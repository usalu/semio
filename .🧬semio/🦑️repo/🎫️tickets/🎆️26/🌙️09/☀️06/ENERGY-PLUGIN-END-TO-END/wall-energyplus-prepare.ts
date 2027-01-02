import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Triangle, Vector3 } from "three";
import Decimal from "decimal.js";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "🗑️generated", "wall-oracle");
const source = resolve(ticket, "🗑️generated/vent-year-f8ftnwy2/ref/bestest-zero-fan/cube.epJSON");
const bytes = readFileSync(source);
const digest = createHash("sha256").update(bytes).digest("hex");
if (digest !== "65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96") throw Error("baseline digest differs");
const model = JSON.parse(bytes.toString("utf8"));
const areas: Record<string, number> = {};
for (const [name, surface] of Object.entries<any>(model["BuildingSurface:Detailed"])) {
  if (surface.zone_name !== "Zone" || surface.outside_boundary_condition !== "Outdoors" || surface.vertices.length !== 4) throw Error("unexpected baseline geometry");
  const vertices = surface.vertices.map((v: any) => new Vector3(v.vertex_x_coordinate, v.vertex_y_coordinate, v.vertex_z_coordinate));
  areas[name] = new Triangle(vertices[0], vertices[1], vertices[2]).getArea() + new Triangle(vertices[0], vertices[2], vertices[3]).getArea();
}
const wallArea = Object.entries<any>(model["BuildingSurface:Detailed"]).filter(([, s]) => s.surface_type === "Wall").reduce((n, [name]) => n + areas[name], 0);
const allArea = Object.values(areas).reduce((a, b) => a + b, 0);
if (wallArea !== 36 || allArea !== 54 || Object.keys(areas).length !== 6) throw Error("basis mismatch");
const rate = 0.00018;
mkdirSync(root, { recursive: true });
const inputs: Record<string, string> = {};
for (const [key, method] of [["wall", "Flow/ExteriorWallArea"], ["all", "Flow/ExteriorArea"]]) {
  const doc = structuredClone(model);
  doc["ZoneInfiltration:DesignFlowRate"] = { "Wall Oracle": {
    zone_or_zonelist_or_space_or_spacelist_name: "Zone", schedule_name: "Schedule 7",
    design_flow_rate_calculation_method: method, flow_rate_per_exterior_surface_area: rate,
    constant_term_coefficient: 1, temperature_term_coefficient: 0,
    velocity_term_coefficient: 0, velocity_squared_term_coefficient: 0, density_basis: "Standard"
  }};
  doc["Output:Variable"]["Wall oracle infiltration"] = { key_value: "*", variable_name: "Zone Infiltration Standard Density Volume Flow Rate", reporting_frequency: "Hourly" };
  const out = Buffer.from(JSON.stringify(doc, null, 2) + "\n");
  writeFileSync(join(root, key + ".epJSON"), out);
  inputs[key] = createHash("sha256").update(out).digest("hex");
}
const evidence = { baselineSha256: digest, weatherSha256: "1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f", areas, wallArea, allArea, rate, wallExpected: new Decimal(rate).mul(wallArea).toNumber(), allExpected: new Decimal(rate).mul(allArea).toNumber(), inputs };
writeFileSync(join(root, "geometry.json"), JSON.stringify(evidence, null, 2) + "\n");
console.log(JSON.stringify(evidence, null, 2));
