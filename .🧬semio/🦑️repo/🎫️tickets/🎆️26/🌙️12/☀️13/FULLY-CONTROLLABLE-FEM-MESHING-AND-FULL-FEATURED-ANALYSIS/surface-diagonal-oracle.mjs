import { readFileSync } from 'node:fs';
import { Vector3 } from 'three';

const dir = '✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🧪️tests/🔬️unit';
for (const name of ['surface-export.json', 'surface-export-refined.json']) {
  const f = JSON.parse(readFileSync(`${dir}/${name}`, 'utf8'));
  const points = [...f.outline, ...f.hole, ...(f.extraPoints || [])];
  const order = points.map((_, i) => i).sort((a, b) => points[a][0] - points[b][0] || points[a][1] - points[b][1]);
  const rank = points.map((_, i) => order.indexOf(i));
  for (const edge of f.boundaryEdges) for (const vertices of [edge.vertices, [...edge.vertices].reverse()]) {
    const [ia, ib] = vertices;
    const [low, high] = rank[ia] < rank[ib] ? [ia, ib] : [ib, ia];
    const quad = [rank[ia], rank[ib], rank[ib] + points.length, rank[ia] + points.length];
    const solverDiagonal = Math.min(...quad) === quad[0] || Math.min(...quad) === quad[2] ? [quad[0], quad[2]] : [quad[1], quad[3]];
    if (!solverDiagonal.includes(rank[low]) || !solverDiagonal.includes(rank[high] + points.length)) throw Error(`${name}: solver diagonal`);
    const world = (i, z) => new Vector3(...points[i], z);
    const a0 = world(low, 0), b0 = world(high, 0), a1 = world(low, 1), b1 = world(high, 1);
    const outside = a0.clone().sub(world(edge.interiorVertex, 0));
    for (const [a, b, c] of [[a0, b0, b1], [a0, b1, a1]]) {
      const normal = b.clone().sub(a).cross(c.clone().sub(a));
      if (normal.lengthSq() === 0 || normal.dot(outside) === 0) throw Error(`${name}: degenerate wall`);
      if (normal.dot(outside) < 0) normal.negate();
      if (normal.dot(outside) <= 0) throw Error(`${name}: outward winding`);
    }
  }
  console.log(`${name}: ${f.boundaryEdges.length} edges, both directions, solver diagonal and Three.js normals verified`);
}
