import assert from "node:assert/strict";
import {Box3, Vector2, Vector3, ShapeUtils} from "three";

const fixture = await Bun.file(new URL("./finishing-booth-oil-wipe-plane.json", import.meta.url)).json();
const near = (a, b) => Math.abs(a - b) <= 1e-10;
const asBox = (bounds, shift) => new Box3(...bounds.map(point => new Vector3(...point).add(shift)));
function replay(row) {
  const offset = new Vector3(...(row.shift ?? [0, 0, 0]));
  const stock = asBox(row.stock ?? fixture.stock, offset);
  const position = new Vector3(...(row.datum ?? fixture.datum)).add(offset);
  const m = {...fixture.settings, ...row.settings};
  const witness = {...fixture.setup, ...row.setup};
  if ((row.material ?? fixture.material) !== "Timber") return {result: "Material"};
  if (!Object.values(m).every(x => Number.isFinite(x) && x > 0) || m.film < 0.000005 || m.film > 0.00005)
    return {result: m.overlap === 0 ? "Tool" : "Invalid"};
  if (!witness.dry || !witness.dustFree || !witness.ventilation) return {result: "Setup"};
  if (!near(position.z, stock.max.z)) return {result: "Datum"};
  if (m.width < m.padWidth || m.depth <= m.padLength || m.overlap >= m.padWidth) return {result: "Tool"};
  const lanes = 1 + Math.ceil((m.width - m.padWidth) / (m.padWidth - m.overlap));
  if (lanes > 512) return {result: "Tool"};
  if (!Number.isInteger(m.surfaceGrit) || m.surfaceGrit < 80 || m.surfaceGrit > 400 ||
      m.wipeTime < 60 || m.wipeTime > 1200 || m.cureTime < 14400 || m.cureTime > 259200)
    return {result: "Timing"};
  const size = new Vector3(m.width, m.depth, m.headHeight);
  const surface = new Box3().setFromCenterAndSize(new Vector3(position.x, position.y, stock.max.z + size.z / 2), size);
  const inSurface = ["x","y"].every(k => surface.min[k] >= stock.min[k] + 1e-6 && surface.max[k] <= stock.max[k] - 1e-6);
  if (!inSurface || m.width < 0.1 || m.width > 2 || m.depth < 0.1 || m.depth > 2) return {result: "Footprint"};
  const support = asBox(witness.support, offset);
  if (!near(support.max.z, stock.min.z) || !["x","y"].every(k => support.min[k] <= stock.min[k] && support.max[k] >= stock.max[k]))
    return {result: "Support"};
   const outline = [[0,0],[m.width,0],[m.width,m.depth],[0,m.depth]].map(p => new Vector2(...p));
  const boxSize = stock.getSize(new Vector3());
  const start = new Vector2(surface.min.x + m.padWidth / 2, surface.min.y + m.padLength / 2);
  const endY = surface.max.y - m.padLength / 2;
  const laneStep = lanes === 1 ? 0 : (m.width - m.padWidth) / (lanes - 1);
  let previous = start, travel = 0;
  for (let lane = 0; lane < lanes; lane++) {
    const x = start.x + lane * laneStep;
    const enter = new Vector2(x, lane % 2 ? endY : start.y);
    const leave = new Vector2(x, lane % 2 ? start.y : endY);
    travel += previous.distanceTo(enter) + enter.distanceTo(leave);
    previous = leave;
  }
  const padSize = new Vector3(m.padWidth,m.padLength,m.headHeight + 0.04);
  const raiseAt = p => new Box3().setFromCenterAndSize(new Vector3(p.x,p.y, stock.max.z + padSize.z / 2),padSize);
  const sweeps = [surface,raiseAt(start),raiseAt(previous)];
  if ((row.occupied ?? []).map(b => asBox(b, offset)).some(b => sweeps.some(sweep => b.intersectsBox(sweep))))
    return {result: "Obstruction"};
  const area = ShapeUtils.area(outline);
  assert(laneStep <= m.padWidth - m.overlap + 1e-10);
  return {result:"Ok", lanes, area, maximumOil: area * m.film, travel, volume: boxSize.x * boxSize.y * boxSize.z};
}
for (const row of fixture.cases) {
  const actual = replay(row);
  assert.equal(actual.result, row.expect, row.id);
  for (const [k,v] of Object.entries(row.reference ?? {}))
    assert(near(actual[k], v), row.id + " " + k + " " + actual[k]);
}
console.log("Finishing Booth Oil Finish: " + fixture.cases.length + " Three.js geometry and process cases passed.");
