/** 🔁️ Parses, projects to SQLite rows and reconstructs a snapshot holding every new record and variant through the TypeScript mirrors of an overlay tree (argument 1); writes the rows for the sqlite3 constraint check (argument 2). */
import { readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const subset = join(process.argv[2], "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any");
const load = (path) => import(pathToFileURL(join(subset, path)).href);
const sqlite = await load("🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts");
const { parseModelSnapshot } = await load("🧬️schema/📸️snapshot/🟦️.ts");
const { parseModelArtifact } = await load("🧬️schema/🟦️.ts");
const diff = await load("🧬️schema/🔺️diff/🟦️.ts");
const s = JSON.parse(readFileSync(join(subset, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🧩️complete/🔣️.json"), "utf8"));

const p = { x: 1, y: 2 }, q = { x: 3, y: 4 }, rgb = { r: 0.1, g: 0.2, b: 0.3 }, vertex = (x, y) => ({ point: { x, y }, bulge: 0.25 });
const ring = [vertex(0, 0), vertex(2, 0), vertex(2, 2)];
const units = { length: "FootInch", area: "SquareFoot", volume: "Litre", angle: "Radian", slope: "Ratio", length_precision: 4, area_precision: 1, volume_precision: 2, angle_precision: 6 };
Object.assign(s.project, { number: "2026-014", client: "Muster AG", address: "Weg 1", status: "Design", issue_date: "2026-12-23", units, pen_widths: [0.13, 0.18] });
const georeference = { crs: "EPSG:2056", description: "LV95", geodetic_datum: "CH1903+", vertical_datum: "LN02", map_projection: "SOM", map_zone: "", eastings: 2683000, northings: 1248000, height: 400, rotation: 0.5, scale: 1 };
s.sites["site/λ"].georeference = georeference;
Object.assign(s.materials["material/Concrete"], { cut_hatch: "concrete", surface_hatch: "tile" });
for (const v of Object.values(s.views)) delete v.hidden;
Object.assign(s.views["witness/000"], { template: "vt", top: 2.3, bottom: 0, section_box: { min: { x: 0, y: 0, z: 0 }, max: { x: 1, y: 1, z: 1 } }, scope_box: "sb", callout: { head: p, corner_radius: 0.1 } });
s.views.drafting = { building: "b", name: "D", kind: "Drafting", depth: 1, scale: 5, detail: "Fine" };
s.viewports["witness/000"].detail_number = "3";
for (const v of Object.values(s.stairs)) v.winders = 3;
const kinds = ["Linear", "Angular", "Radial", "Diameter"];
Object.values(s.dimensions).forEach((v, i) => i % 4 && (v.kind = kinds[i % 4]));
const roof = Object.values(s.roofs)[0];
const shapes = [{ Barrel: { rise: 1.5, ridge_direction: 0 } }, { Butterfly: { pitch: 0.2, ridge_direction: 1 } }, { Gambrel: { lower_pitch: 1, upper_pitch: 0.5, break_run: 1, ridge_direction: 0 } }, { PerEdge: { edges: [{ slope: 0.5 }, {}, { slope: 0.4 }, {}] } }];
shapes.forEach((shape, i) => (s.roofs["new/" + i] = { ...roof, shape }));
const graphic = { hidden: false, halftone: true, line_weight: 3, line_style: "ls", colour: rgb, pattern: "brick" };
const filter = { key: { Field: { field: "Name" } }, op: "Contains", value: "Fire" };
const on = { View: { view: "drafting" } };
const detail = (shape, extra = {}) => ({ on, shape, order: -2, ...extra });
Object.assign(s, {
  pins: { w1: { reason: "" }, w2: { reason: "surveyed" } },
  line_styles: { ls: { name: "Hidden", weight: 2, pattern: [3, -1.5, 0], colour: rgb }, solid: { name: "Solid", weight: 9, pattern: [] } },
  object_styles: { Mep: { projection_weight: 2, cut_weight: 7 }, Walls: { projection_weight: 3, cut_weight: 5, line_style: "ls", colour: rgb } },
  view_templates: { vt: { name: "Fire", scale: 50, detail: "Fine", phase: "New", top: 2, cut_height: 1, bottom: 0 }, empty: { name: "Empty" } },
  view_filters: { fl: { name: "Fire walls", categories: ["Wall", "Foundation"], rules: [filter] } },
  element_overrides: { "v1.w1": { view: "v1", element: "w1", graphic } },
  category_overrides: { "v1.Walls": { owner: "v1", category: "Walls", graphic: { hidden: true } }, "v1.Mep": { owner: "v1", category: "Mep", graphic: { colour: rgb } } },
  filter_overrides: { "v1.fl": { owner: "v1", filter: "fl", graphic, order: 1.5 }, "vt.fl": { owner: "vt", filter: "fl", graphic: { halftone: false } } },
  details: {
    line: detail({ Line: { path: ring, closed: true } }, { line_style: "ls" }),
    region: detail({ Region: { boundary: ring, holes: [ring, ring], pattern: "concrete", colour: rgb } }),
    mask: detail({ Region: { boundary: ring, holes: [] } }),
    insulation: detail({ Insulation: { start: p, end: q, width: 0.16 } }),
    break: detail({ Break: { start: p, end: q, size: 0.1 } }),
    component: detail({ Component: { family: "f", position: p, rotation: 1, mirrored: true, parameters: [{ name: "w", value: "2*3" }] } }),
    callout: detail({ Callout: { min: p, max: q, view: "drafting" } }),
  },
  spots: { e: { on, kind: "Elevation", position: p, element: "slab", offset: q, slope_format: "Percent", style: "std", name: "" }, c: { on: { Storey: { storey: "s0" } }, kind: "Coordinate", position: p, offset: q, slope_format: "Degrees", style: "std", name: "n" } },
  scope_boxes: { sb: { building: "b", name: "Wing", origin: p, rotation: 0.5, width: 4, depth: 2, bottom: -0.5, top: 6 } },
  revision_clouds: { a: { on: { Sheet: { sheet: "sh" } }, revision: "rv", boundary: [p, q, p], arc: 8, name: "" }, b: { on: { View: { view: "v1" } }, revision: "rv", boundary: [p, q, p], arc: 2, name: "b" } },
  keynotes: { n1: { code: "04", text: "Masonry" }, n2: { code: "04.21", text: "Brick", parent: "n1" } },
  keynote_assignments: { wt1: { target: "n2" } },
  foundation_types: { ft: { name: "Strip", width: 0.6, depth: 0.3, length: 0.6, material: "c" } },
  foundations: Object.fromEntries([{ Wall: { wall: "w1", offset: 0.1 } }, { Line: { axis: { Line: { start: p, end: q } } } }, { Line: { axis: { Arc: { start: p, end: q, bulge: 0.5 } } } }, { Point: { position: p, rotation: 1 } }, { Column: { column: "c1" } }].map((support, i) => ["f" + i, { storey: "s0", foundation_type: "ft", support, top_offset: -0.1, phase: "New", name: "f" }])),
  terrains: { t: { site: "site/λ", name: "Ground", points: [{ x: 0, y: 0, z: 0 }, { x: 1, y: 0, z: 1 }, { x: 0, y: 1, z: 2 }], boundary: [p, q], material: "soil", contour_interval: 0.5 } },
  building_pads: { bp: { terrain: "t", name: "Pad", boundary: ring, elevation: 1, thickness: 0.2, batter: 0, material: "gravel" } },
});

const clean = (value) => (Array.isArray(value) ? value.map(clean) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).filter(([, v]) => v !== undefined).map(([k, v]) => [k, clean(v)])) : value);
assert.deepEqual(clean(parseModelSnapshot(s)), s, "snapshot parser");
for (const key of ["pins", "details", "spots", "view_templates", "filter_overrides", "foundations", "terrains", "roofs", "views", "project", "revision_clouds"]) assert.deepEqual(clean(parseModelArtifact({ schema: s.schema, project: s.project, [key]: s[key] })[key]), s[key], "artifact parser " + key);
const wire = { views: { v: { entry: "Patched", value: { template: { value: null }, top: { value: 2 }, callout: { value: { head: p, corner_radius: 0 } } } } }, category_overrides: { "v.Walls": { entry: "Patched", value: { hidden: { value: true }, colour: { value: null } } } }, filter_overrides: { "v.fl": { entry: "Patched", value: { order: { value: null } } } }, terrains: { t: { entry: "Patched", value: { points: s.terrains.t.points } } }, pins: { w: { entry: "Deleted" } }, keynote_assignments: { wt1: { entry: "Created", value: { target: "n1" } } }, project: { units, pen_widths: [], number: "1" } };
assert.deepEqual(clean(diff.parseModelDiff(wire)), wire, "diff parser");

const database = await sqlite.bimModelSnapshotToSqliteDatabase(s);
const restored = await sqlite.bimModelSnapshotFromSqliteDatabase(database);
assert.deepEqual(clean(restored), s, "sqlite round trip");
writeFileSync(process.argv[3], JSON.stringify(database.tables.map((t) => [t.name, t.rows.map((r) => r.values)]), (_, v) => (typeof v === "bigint" ? "#" + v : v)));
console.log("parsers and sqlite round trip OK:", database.tables.length, "tables,", database.tables.reduce((n, t) => n + t.rows.length, 0), "rows");
