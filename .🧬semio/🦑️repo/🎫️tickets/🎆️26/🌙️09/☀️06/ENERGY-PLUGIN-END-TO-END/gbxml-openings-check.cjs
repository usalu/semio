const fs = require("node:fs");
const assert = require("node:assert/strict");
const { XMLParser } = require("fast-xml-parser");
const clipping = require("polygon-clipping");
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/";
const xml = new XMLParser({ ignoreAttributes: false }).parse(fs.readFileSync(root + "openings.xml", "utf8")).gbXML;
const expected = JSON.parse(fs.readFileSync(root + "openings.json", "utf8"));
const rows = { ...expected.doors, ...expected.windows };
const array = value => value == null ? [] : Array.isArray(value) ? value : [value];
const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-6, `${a} != ${b}`);
const points = element => element.PlanarGeometry.PolyLoop.CartesianPoint.map(p => p.Coordinate.map(Number));
const ringArea = ring => Math.abs(ring.slice(1).reduce((sum, p, i) => sum + ring[i][0] * p[1] - p[0] * ring[i][1], 0)) / 2;
const found = new Set();
for (const surface of array(xml.Campus.Surface)) for (const opening of array(surface.Opening)) {
  const row = rows[opening.Name];
  if (!row) { assert.ok(expected.skipped.includes(opening.Name)); continue; }
  found.add(opening.Name);
  assert.equal(surface.Name, row.surface);
  const vertices = points(opening), host = points(surface);
  const span = axis => Math.max(...vertices.map(p => p[axis])) - Math.min(...vertices.map(p => p[axis]));
  const axes = [0, 1, 2].sort((a, b) => span(b) - span(a)).slice(0, 2);
  const ring = vertices.map(p => axes.map(axis => p[axis]));
  ring.push(ring[0]);
  const polygon = clipping.union([ring]);
  const area = polygon.reduce((sum, poly) => sum + ringArea(poly[0]) - poly.slice(1).reduce((n, hole) => n + ringArea(hole), 0), 0);
  near(area, row.areaM2);
  near(span(2), row.heightM);
  near(Math.min(...vertices.map(p => p[2])) - Math.min(...host.map(p => p[2])), row.sillM);
  if (row.uValueWM2K) {
    assert.equal(opening["@_windowTypeIdRef"], xml.WindowType["@_id"]);
    near(xml.WindowType["U-value"]["#text"], row.uValueWM2K);
    near(xml.WindowType.SolarHeatGainCoeff["#text"], row.shgc);
    near(xml.WindowType.Transmittance["#text"], row.vlt);
  }
}
assert.deepEqual([...found].sort(), Object.keys(rows).sort());
console.log(`Verified ${found.size} openings with fast-xml-parser and polygon-clipping`);
