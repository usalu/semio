import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
const require = createRequire(resolve('package.json'));
const clip = require('polygon-clipping');
const fixture = JSON.parse(await readFile('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/▨️hatch/cases.json', 'utf8'));
const cases = fixture.cases;
const inside = (ring, [x, y]) => ring.reduce((hit, a, i) => { const b = ring[(i + 1) % ring.length]; return hit !== ((a[1] > y) !== (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])); }, false);
const area = ring => Math.abs(ring.reduce((sum, a, i) => { const b = ring[(i + 1) % ring.length]; return sum + a[0] * b[1] - b[0] * a[1]; }, 0) / 2);
for (const test of cases) {
  const membership = test.outlines.map(ring => inside(ring, test.pick));
  const index = membership.indexOf(true);
  let result = [[test.outlines[index]]];
  for (let i = 0; i < test.outlines.length; i++) {
    if (i !== index) result = membership[i] ? clip.intersection(result, [test.outlines[i]]) : clip.difference(result, [test.outlines[i]]);
  }
  const face = result.find(poly => inside(poly[0], test.pick) && !poly.slice(1).some(ring => inside(ring, test.pick)));
  if (!face) throw Error(test.name + ': missing face');
  const actual = area(face[0]) - face.slice(1).reduce((sum, ring) => sum + area(ring), 0);
  if (Math.abs(actual - test.area) > 1e-8 || face.length - 1 !== test.holes) throw Error(test.name + ': wrong region');
  for (const sample of test.samples) {
    const filled = inside(face[0], sample.point) && !face.slice(1).some(ring => inside(ring, sample.point));
    if (filled !== sample.filled) throw Error(test.name + ": wrong sample " + sample.point);
  }
  console.log(test.name, actual, face.length - 1);
}

const p = fixture.projection;
const remote = Array.from({length: p.remote.count}, (_, i) => { const x = p.remote.firstX + i * p.remote.spacing; return [[x, 0], [x + p.remote.width, 0], [x + p.remote.width, p.remote.height], [x, p.remote.height]]; });
const polygons = [p.frame, p.crossing, ...remote];
const box = ring => [Math.min(...ring.map(p => p[0])), Math.min(...ring.map(p => p[1])), Math.max(...ring.map(p => p[0])), Math.max(...ring.map(p => p[1]))];
const intersects = (a, b) => a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3];
const point = [...p.pick, ...p.pick];
const frameCandidates = polygons.filter(ring => intersects(box(ring), point)).length;
const regionCandidates = polygons.filter(ring => intersects(box(ring), box(p.frame))).length;
if (frameCandidates !== p.frameCandidates || regionCandidates !== p.regionCandidates) throw Error('projection work count');
console.log('projection candidates', frameCandidates, regionCandidates, 'of', polygons.length);
