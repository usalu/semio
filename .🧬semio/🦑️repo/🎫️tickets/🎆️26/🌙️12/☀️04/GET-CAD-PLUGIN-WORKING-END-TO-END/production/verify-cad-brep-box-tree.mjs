/** 📐️ Compares the box inventory with boundary connectivity from Three.js. */
import assert from "node:assert/strict";
import { BoxGeometry } from "three";
import expected from "./cad-brep-box-tree.json" with { type: "json" };

const box = new BoxGeometry(2, 3, 4);
const positions = box.getAttribute("position");
const index = box.getIndex();
const vertex = row => [positions.getX(row), positions.getY(row), positions.getZ(row)].join(",");
const uniqueVertices = new Set();
const edgeFaces = new Map();
const boundaries = box.groups.map(({ start, count }, face) => {
  const edges = new Map();
  for (let at = start; at < start + count; at += 3) {
    const corners = [0, 1, 2].map(offset => vertex(index.getX(at + offset)));
    corners.forEach(corner => uniqueVertices.add(corner));
    for (let side = 0; side < corners.length; side++) {
      const pair = [corners[side], corners[(side + 1) % corners.length]];
      const key = [...pair].sort().join("|");
      const orientations = edges.get(key) ?? [];
      orientations.push(pair[0] < pair[1] ? 1 : -1);
      edges.set(key, orientations);
    }
  }
  const boundary = [...edges].filter(([, uses]) => uses.length === 1);
  assert.equal(boundary.length, 4);
  for (const [edge, [direction]] of boundary) {
    const incidence = edgeFaces.get(edge) ?? [];
    incidence.push({ face, direction });
    edgeFaces.set(edge, incidence);
  }
  return boundary;
});
const neighbors = boundaries.map(() => []);
for (const incidence of edgeFaces.values()) {
  assert.equal(incidence.length, 2);
  const [first, second] = incidence;
  assert.equal(first.direction, -second.direction);
  neighbors[first.face].push(second.face);
  neighbors[second.face].push(first.face);
}
const pending = new Set(neighbors.keys());
let shells = 0;
while (pending.size) {
  shells++;
  const connected = [pending.values().next().value];
  while (connected.length) {
    const face = connected.pop();
    if (pending.delete(face)) connected.push(...neighbors[face]);
  }
}
assert.deepEqual({
  solids: shells, shells, faces: boundaries.length, loops: boundaries.length,
  coedges: boundaries.flat().length, edges: edgeFaces.size, vertices: uniqueVertices.size,
}, expected);
box.dispose();
console.log(JSON.stringify(expected));
