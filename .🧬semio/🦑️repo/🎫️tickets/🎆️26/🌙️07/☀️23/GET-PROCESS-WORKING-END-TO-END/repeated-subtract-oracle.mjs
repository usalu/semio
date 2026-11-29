import { writeFileSync } from "node:fs";
import loadManifold from "/Users/ueli/.l/hpilot/node_modules/manifold-3d/manifold.js";
const out = process.argv[2];
const segments = 360;
const cases = [
  { id: "box-saw-through-slot", stock: [1, 1, 1], tool: { kind: "box", size: [0.2, 2, 2], translate: [0.4, -0.5, -0.5] } },
  { id: "box-saw-blind-notch", stock: [1, 1, 1], tool: { kind: "box", size: [0.2, 2, 0.5], translate: [0.4, -0.5, 0.75] } },
  { id: "box-saw-flush-slot", stock: [1, 1, 1], tool: { kind: "box", size: [0.2, 1, 0.5], translate: [0.4, 0, 0.5] } },
  { id: "box-saw-corner-notch", stock: [1, 1, 1], tool: { kind: "box", size: [0.3, 0.3, 0.3], translate: [0.85, 0.85, 0.85] } },
  { id: "box-saw-edge-notch", stock: [1, 1, 1], tool: { kind: "box", size: [0.3, 2, 0.3], translate: [0.85, -0.5, 0.85] } },
  { id: "box-saw-corner-flush", stock: [1, 1, 1], tool: { kind: "box", size: [0.15, 0.15, 0.15], translate: [0.85, 0.85, 0.85] } },
  { id: "cylinder-drill-through", stock: [1, 1, 1], tool: { kind: "cylinder", radius: 0.2, height: 2, translate: [0.5, 0.5, -0.5] } },
  { id: "cylinder-drill-blind", stock: [1, 1, 1], tool: { kind: "cylinder", radius: 0.2, height: 0.5, translate: [0.5, 0.5, 0.75] } },
  { id: "cylinder-drill-flush-bottom", stock: [1, 1, 1], tool: { kind: "cylinder", radius: 0.2, height: 0.5, translate: [0.5, 0.5, 0] } },
];
const wasm = await loadManifold();
wasm.setup();
const shape = (spec) => {
  const s = spec.kind === "box" ? wasm.Manifold.cube([...spec.size], false) : wasm.Manifold.cylinder(spec.height, spec.radius, spec.radius, segments, false);
  return s.translate([...spec.translate]);
};
const fixture = { oracleSegments: segments, tolerance: { volume: 2e-3, area: 4e-3 }, cases: [] };
for (const c of cases) {
  const stock = shape({ kind: "box", size: c.stock, translate: [0, 0, 0] });
  const tool = shape(c.tool);
  const once = stock.subtract(tool);
  const twice = once.subtract(tool);
  fixture.cases.push({ id: c.id, stock: { kind: "box", size: c.stock }, tool: c.tool, expected: { volume: twice.volume(), area: twice.surfaceArea(), singleVolume: once.volume() } });
  console.error(c.id, once.volume(), twice.volume(), twice.surfaceArea());
}
writeFileSync(out, JSON.stringify(fixture, null, 1));
