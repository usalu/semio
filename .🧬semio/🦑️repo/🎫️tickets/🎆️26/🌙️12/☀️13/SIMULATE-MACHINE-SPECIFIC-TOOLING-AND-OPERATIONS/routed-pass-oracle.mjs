import { readFileSync } from 'node:fs';
import { Shape, ExtrudeGeometry } from 'three';
const fixture = JSON.parse(readFileSync(new URL('./routed-pass-fixture.json', import.meta.url)));
const r = fixture.diameter / 2;
const length = fixture.path[1][0] - fixture.path[0][0];
const shape = new Shape();
shape.moveTo(0, -r);
shape.lineTo(length, -r);
shape.absarc(length, 0, r, -Math.PI / 2, Math.PI / 2, false);
shape.lineTo(0, r);
shape.absarc(0, 0, r, Math.PI / 2, 3 * Math.PI / 2, false);
const geometry = new ExtrudeGeometry(shape, { depth: fixture.depth, bevelEnabled: false, curveSegments: 512 });
const p = geometry.getAttribute('position');
let volume = 0;
for (let i = 0; i < p.count; i += 3) {
  const ax = p.getX(i), ay = p.getY(i), az = p.getZ(i);
  const bx = p.getX(i + 1), by = p.getY(i + 1), bz = p.getZ(i + 1);
  const cx = p.getX(i + 2), cy = p.getY(i + 2), cz = p.getZ(i + 2);
  volume += (ax * (by * cz - bz * cy) + ay * (bz * cx - bx * cz) + az * (bx * cy - by * cx)) / 6;
}
volume = Math.abs(volume);
if (Math.abs(volume - fixture.expected.sweptVolume) > fixture.expected.sweptVolume * 1e-5) throw Error('three.js swept volume disagrees with analytic fixture');
console.log(JSON.stringify({volume, expected: fixture.expected.sweptVolume}));
