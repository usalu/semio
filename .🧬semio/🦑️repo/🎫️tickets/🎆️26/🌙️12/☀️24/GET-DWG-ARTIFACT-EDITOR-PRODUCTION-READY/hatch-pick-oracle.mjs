import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
const clip = createRequire(resolve('package.json'))('polygon-clipping');
const fixture = JSON.parse(await readFile('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/▨️hatch-pick/cases.json', 'utf8'));
const inside = (ring, [x, y]) => ring.reduce((hit, a, i) => { const b = ring[(i + 1) % ring.length]; return hit !== ((a[1] > y) !== (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])); }, false);
const area = ring => Math.abs(ring.reduce((sum, a, i) => { const b = ring[(i + 1) % ring.length]; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2);
for (const test of fixture.cases) {
  const rings = test.rings.map(ring => ring.kind === 'rectangle' ? [ring.points[0], [ring.points[1][0], ring.points[0][1]], ring.points[1], [ring.points[0][0], ring.points[1][1]]] : ring.points);
  if (test.rings[0].kind === 'arcs') {
    const { center, radius } = test.rings[0];
    if (Math.abs(Math.PI * radius ** 2 - test.area) > 1e-8) throw Error(test.name);
    for (const [a, b] of test.extra ?? []) {
      const dx = b[0] - a[0], dy = b[1] - a[1];
      const t = Math.max(0, Math.min(1, ((center[0] - a[0]) * dx + (center[1] - a[1]) * dy) / (dx * dx + dy * dy)));
      if (Math.hypot(a[0] + t * dx - center[0], a[1] + t * dy - center[1]) <= radius) throw Error(test.name + ': branch touches circle');
    }
    console.log(test.name, test.area, 0); continue;
  }
  const outer = rings[0], bounds = [Math.min(...outer.map(p => p[0])), Math.min(...outer.map(p => p[1])), Math.max(...outer.map(p => p[0])), Math.max(...outer.map(p => p[1]))];
  const edges = test.rings.flatMap((ring, i) => ring.kind === 'lines' ? rings[i].map((p, j) => [p, rings[i][(j + 1) % rings[i].length]]) : []);
  for (const edge of test.extra ?? []) if (Math.max(edge[0][0], edge[1][0]) >= bounds[0] && Math.min(edge[0][0], edge[1][0]) <= bounds[2] && Math.max(edge[0][1], edge[1][1]) >= bounds[1] && Math.min(edge[0][1], edge[1][1]) <= bounds[3]) edges.push(edge);
  const degree = new Map(); for (const edge of edges) for (const p of edge) degree.set(p.join(','), (degree.get(p.join(',')) ?? 0) + 1);
  if ([...degree.values()].some(value => value > 2)) { if (test.area !== null) throw Error(test.name); console.log(test.name, 'branched'); continue; }
  const membership = rings.map(ring => inside(ring, test.pick));
  const index = membership.indexOf(true); let result = [[rings[index]]];
  for (let i = 0; i < rings.length; i++) if (i !== index) result = membership[i] ? clip.intersection(result, [rings[i]]) : clip.difference(result, [rings[i]]);
  const face = result.find(poly => inside(poly[0], test.pick) && !poly.slice(1).some(ring => inside(ring, test.pick)));
  const actual = area(face[0]) - face.slice(1).reduce((sum, ring) => sum + area(ring), 0);
  if (Math.abs(actual - test.area) > 1e-8 || face.length - 1 !== test.holes) throw Error(test.name);
  console.log(test.name, actual, face.length - 1);
}
