const fs = require("node:fs");
const assert = require("node:assert/strict");
const clipping = require("polygon-clipping");
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧪️tests/🚪️openings/";
const document = JSON.parse(fs.readFileSync(root + "openings.epJSON"));
const expected = JSON.parse(fs.readFileSync(root + "openings.json"));
const rows = { ...expected.doors, ...expected.windows };
const surfaces = document["BuildingSurface:Detailed"];
const openings = document["FenestrationSurface:Detailed"];
const points = fields => Array.from({length: 4}, (_, i) => ["x", "y", "z"].map(axis => fields[`vertex_${i + 1}_${axis}_coordinate`]));
const area = ring => Math.abs(ring.slice(1).reduce((sum, p, i) => sum + ring[i][0] * p[1] - p[0] * ring[i][1], 0)) / 2;
for (const [name, row] of Object.entries(rows)) {
  const object = openings[name], vertices = points(object), host = surfaces[object.building_surface_name].vertices.map(vertex => [vertex.vertex_x_coordinate, vertex.vertex_y_coordinate, vertex.vertex_z_coordinate]);
  assert.equal(object.building_surface_name, row.surface);
  const span = axis => Math.max(...vertices.map(p => p[axis])) - Math.min(...vertices.map(p => p[axis]));
  const axes = [0, 1, 2].sort((a, b) => span(b) - span(a)).slice(0, 2);
  const ring = vertices.map(p => axes.map(axis => p[axis])); ring.push(ring[0]);
  const polygons = clipping.union([ring]);
  assert.ok(Math.abs(polygons.reduce((n, polygon) => n + area(polygon[0]) - polygon.slice(1).reduce((s, hole) => s + area(hole), 0), 0) - row.areaM2) < 1e-6);
  assert.ok(Math.abs(span(2) - row.heightM) < 1e-6);
  assert.ok(Math.abs(Math.min(...vertices.map(p => p[2])) - Math.min(...host.map(p => p[2])) - row.sillM) < 1e-6);
  if (row.construction) assert.equal(object.construction_name, row.construction);
  if (object.outside_boundary_condition_object) assert.equal(openings[object.outside_boundary_condition_object].outside_boundary_condition_object, name);
}
assert.equal(expected.mirrored.length + Object.keys(rows).length, Object.keys(openings).length);
console.log(`Verified ${Object.keys(rows).length} openings and ${expected.mirrored.length} reciprocal peers using polygon-clipping`);
