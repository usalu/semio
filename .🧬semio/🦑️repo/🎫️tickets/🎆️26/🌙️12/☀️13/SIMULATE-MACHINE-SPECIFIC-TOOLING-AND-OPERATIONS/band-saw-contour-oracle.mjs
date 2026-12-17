import { readFileSync } from 'node:fs';
import { Shape, ExtrudeGeometry } from 'three';

const fixture = JSON.parse(readFileSync('✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/band-saw-curve.json'));
const { min, max } = fixture.stock;
const [cx, cy] = fixture.circle.center;
const radius = fixture.circle.radius;
const inner = radius - fixture.blade.kerf / 2;
const outer = radius + fixture.blade.kerf / 2;
const height = max[2] - min[2];
if (min[0] !== 0 || min[1] !== 0 || cx !== 0 || cy !== 0 || !(inner > 0)) throw Error('oracle expects the canonical first-quadrant fixture');
const clippedHeight = (r, x) => Math.min(max[1], Math.sqrt(Math.max(0, r*r - x*x)));
const integrate = (n) => {
  const dx = (max[0] - min[0]) / n;
  let area = 0;
  for (let i = 0; i < n; i++) {
    const x = min[0] + (i + 0.5) * dx;
    area += Math.max(0, clippedHeight(outer, x) - clippedHeight(inner, x)) * dx;
  }
  return area * height;
};
const clippedDisk = (r) => {
  const split = Math.sqrt(r*r - max[1]*max[1]);
  const primitive = (x) => (x*Math.sqrt(r*r - x*x) + r*r*Math.asin(x/r)) / 2;
  return max[1]*split + primitive(max[0]) - primitive(split);
};
const exact = (clippedDisk(outer) - clippedDisk(inner)) * height;
const quadrature = integrate(1_000_000);
const coarse = integrate(500_000);
if (Math.abs(quadrature - exact) > 1e-14) throw Error('integration disagrees with closed form');
if (Math.abs(quadrature - coarse) > 1e-14) throw Error('midpoint integration has not converged');


const area = (points) => points.reduce((sum, p, i) => { const q = points[(i + 1) % points.length]; return sum + p.x*q.y - q.x*p.y; }, 0) / 2;
const volume = (shape) => {
  if (area(shape.getPoints(512)) <= 0) throw Error('piece outline is not counterclockwise');
  const geometry = new ExtrudeGeometry(shape, { depth: height, bevelEnabled: false, curveSegments: 512 });
  const p = geometry.getAttribute('position');
  let signed = 0;
  for (let i = 0; i < p.count; i += 3) {
    const ax = p.getX(i), ay = p.getY(i), az = p.getZ(i);
    const bx = p.getX(i+1), by = p.getY(i+1), bz = p.getZ(i+1);
    const dx = p.getX(i+2), dy = p.getY(i+2), dz = p.getZ(i+2);
    signed += (ax*(by*dz-bz*dy) + ay*(bz*dx-bx*dz) + az*(bx*dy-by*dx)) / 6;
  }
  geometry.dispose();
  return Math.abs(signed);
};
const edge = (r) => {
  const right = [max[0], Math.sqrt(r*r - max[0]*max[0])];
  const top = [Math.sqrt(r*r - max[1]*max[1]), max[1]];
  return { right, top, start: Math.atan2(right[1], right[0]), end: Math.atan2(top[1], top[0]) };
};
const a = edge(inner), b = edge(outer);
if (!(a.start < a.end && b.start < b.end)) throw Error('unexpected arc direction');
const main = new Shape();
main.moveTo(0, 0); main.lineTo(max[0], 0); main.lineTo(...a.right);
main.absarc(cx, cy, inner, a.start, a.end, false); main.lineTo(0, max[1]); main.closePath();
const corner = new Shape();
corner.moveTo(...b.right); corner.lineTo(max[0], max[1]); corner.lineTo(...b.top);
corner.absarc(cx, cy, outer, b.end, b.start, true); corner.closePath();
const mainVolume = volume(main), cornerVolume = volume(corner);
const removedThree = (max[0]-min[0])*(max[1]-min[1])*height - mainVolume - cornerVolume;
if (Math.abs(removedThree - quadrature) > 1e-10) throw Error('Three.js extrusions disagree with clipped-circle integration');
console.log(JSON.stringify({ exact, quadrature, midpointDelta: Math.abs(quadrature - coarse), removedThree, mainVolume, cornerVolume, positiveSweep: a.end-a.start, negativeSweep: b.start-b.end }));

if (Math.abs(quadrature - fixture.expected.removedVolume) > 1e-14) throw Error(`fixture ${fixture.expected.removedVolume} differs from quadrature ${quadrature}`);
