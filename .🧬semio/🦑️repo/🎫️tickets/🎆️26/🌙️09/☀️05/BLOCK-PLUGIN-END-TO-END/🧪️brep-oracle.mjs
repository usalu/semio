import { mergeVertices } from "three/addons/utils/BufferGeometryUtils.js";
import { ParametricGeometry } from "three/addons/geometries/ParametricGeometry.js";
import { NURBSCurve } from "three/addons/curves/NURBSCurve.js";
import { verifyThroughHoleTriangles } from "./🧪️brep-through-hole-oracle.mjs";
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { strict as assert } from 'node:assert';
const root = process.cwd();
const require = createRequire(root + '/package.json');
const { Validator } = require('jsonschema');
const { vec3, mat4 } = require('gl-matrix');
const { ArcCurve, Box2, CylinderGeometry, EllipseCurve, Line3, ShapeUtils, Triangle, Vector2, Vector3, Vector4 } = require('three');
const schema = JSON.parse(readFileSync(root + '/✏️s/🔌️plugins/🧱️block/🧬️schema/🧊️brep-admission/🔣️.json', 'utf8'));
const fixture = JSON.parse(readFileSync(root + '/✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json', 'utf8'));
const validator = new Validator();
const metadata = { sourceId: fixture.sourceId, unit: fixture.unit, frame: fixture.frame };
assert.equal(validator.validate(metadata, schema).valid, true);
for (const invalid of [{...metadata, unit: 'inch'}, {...metadata, frame: 'left-handed'}, {...metadata, sourceId: ''}, {...metadata, sourceId: '   '}, {...metadata, unit: null}]) assert.equal(validator.validate(invalid, schema).valid, false);
const [a,b,c] = fixture.positions;
const u = vec3.subtract(vec3.create(), b, a);
const v = vec3.subtract(vec3.create(), c, a);
assert.deepEqual(Array.from(vec3.cross(vec3.create(), u, v)), [0,0,2]);
const transform = mat4.fromValues(0.001,0,0,0, 0,0,-0.001,0, 0,0.001,0,0, 0,0,0,1);
const actual = fixture.positions.map(point => Array.from(vec3.transformMat4(vec3.create(), point, transform)));
const expected = [[0,0,0], [0.002,0,0], [0,0,-0.001]];
for (let i=0;i<3;i++) for (let j=0;j<3;j++) assert.ok(Math.abs(actual[i][j]-expected[i][j]) < 1e-8);
const turns = points => points.map((a,i) => {
  const b = points[(i+1)%points.length], c = points[(i+2)%points.length];
  return vec3.cross(vec3.create(), vec3.subtract(vec3.create(), b, a), vec3.subtract(vec3.create(), c, b))[2];
});
assert.ok(turns(fixture.squarePositions).every(turn => turn > 0));
assert.ok(turns(fixture.concavePositions).some(turn => turn < 0));
const ring2d = key => fixture[key].map(([x, y]) => new Vector2(x, y));
for (const { outline, area, minimumTriangles } of fixture.facePreviews) {
  const ring = ring2d(outline);
  const triangles = ShapeUtils.triangulateShape(ring, []);
  assert.ok(triangles.length >= minimumTriangles);
  const covered = triangles.reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map(i => ring[i]))), 0);
  assert.ok(Math.abs(covered - area) < 1e-12);
  assert.ok(Math.abs(ShapeUtils.area(ring) - area) < 1e-12);
}
const [crossA, crossB, crossC, crossD] = ring2d("crossedPositions");
const side = (a, b, point) => b.clone().sub(a).cross(point.clone().sub(a));
assert.ok(side(crossA, crossB, crossC) * side(crossA, crossB, crossD) < 0);
assert.ok(side(crossC, crossD, crossA) * side(crossC, crossD, crossB) < 0);
assert.equal(ShapeUtils.area(ring2d("flatPositions")), 0);
console.log("Three.js matched concave and convex coverage, crossing and empty-area controls");
const [d,e,f] = fixture.secondFacePositions;
assert.deepEqual(Array.from(vec3.cross(vec3.create(), vec3.subtract(vec3.create(),e,d), vec3.subtract(vec3.create(),f,d))), [0,0,6]);
assert.ok(Math.min(...fixture.secondFacePositions.map(point => point[0])) > Math.max(...fixture.positions.map(point => point[0])));
const faceFixture = JSON.parse(readFileSync(root + '/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/🧪️tests/🧫️fixtures/🪪️face-map.json', 'utf8'));
assert.deepEqual(faceFixture.faces.map(face => face.id), ['north-face', 'south-face', '42']);
assert.equal(new Set(faceFixture.faces.map(face => face.id)).size, faceFixture.faces.length);
const adjacent = fixture.adjacent;
for (const [i,j,k] of adjacent.triangles) {
  const a = adjacent.vertices[i], b = adjacent.vertices[j], c = adjacent.vertices[k];
  const cross = vec3.cross(vec3.create(), vec3.subtract(vec3.create(),b,a), vec3.subtract(vec3.create(),c,a));
  assert.ok(cross[2] > 0);
}
const common = adjacent.triangles[0].filter(index => adjacent.triangles[1].includes(index));
assert.deepEqual(common, [1,2]);
const sourcePackSchema = JSON.parse(readFileSync(root + '/✏️s/🔌️plugins/🧱️block/🧬️schema/🧊️brep-source-pack/🔣️.json', 'utf8'));
const structuralPack = { ...metadata, snapshotPack: [1,2,3] };
assert.equal(validator.validate(structuralPack, sourcePackSchema).valid, true);
assert.equal(validator.validate({ ...structuralPack, snapshotPack: [] }, sourcePackSchema).valid, false);
assert.equal(validator.validate({ ...structuralPack, approximation: 0.01 }, sourcePackSchema).valid, false);
process.stdout.write('BRep fixture: schema and independent triangle oracle passed\n');

const wireFixture = JSON.parse(readFileSync(root + "/✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-source-wire.json", "utf8"));
const packSchema = JSON.parse(readFileSync(root + "/✏️s/🔌️plugins/🧱️block/🧬️schema/🧊️brep-source-pack/🔣️.json", "utf8"));
assert.ok(validator.validate({sourceId:wireFixture.sourceId, unit:wireFixture.unit, frame:wireFixture.frame, snapshotPack:wireFixture.sampleSnapshot},packSchema).valid);
const idBytes = Buffer.from(wireFixture.sourceId, "utf8");
const header = Buffer.alloc(13);
Buffer.from(wireFixture.prefix).copy(header);
header.writeUInt16LE(idBytes.length, 7);
header.writeUInt32LE(wireFixture.sampleSnapshot.length, 9);
assert.equal(Buffer.concat([header,idBytes,Buffer.from(wireFixture.sampleSnapshot)]).toString("hex"),wireFixture.sampleWireHex);
console.log("BRep source wire: schema and independent Buffer oracle passed");

for (const opening of fixture.openingFaces) {
  const shape = opening.outer.map(([x, y]) => new Vector2(x, y));
  const hole = opening.inner.map(([x, y]) => new Vector2(x, y));
  const bounds = new Box2().setFromPoints(shape);
  const cut = new Box2().setFromPoints(hole);
  const strictlyInterior = cut.min.x > bounds.min.x && cut.min.y > bounds.min.y && cut.max.x < bounds.max.x && cut.max.y < bounds.max.y;
  assert.equal(strictlyInterior, opening.area !== null, opening.name);
  if (!strictlyInterior) continue;
  const triangles = ShapeUtils.triangulateShape(shape, [hole]);
  const coordinates = [...shape, ...hole];
  assert.equal(triangles.length, opening.triangles);
  const center = cut.getCenter(new Vector2());
  const point = index => new Vector3(coordinates[index].x, coordinates[index].y, 0);
  let area = 0;
  for (const [a, b, c] of triangles) {
    const triangle = new Triangle(point(a), point(b), point(c));
    area += triangle.getArea();
    assert.equal(triangle.containsPoint(new Vector3(center.x, center.y, 0)), false);
  }
  assert.equal(area, opening.area);
}

const solid = fixture.throughHole;
const edgeDirections = new Map();
const solidTriangles = [];
const toWorld = ({ x, y, z }) => new Vector3(x, z, -y);
for (const face of solid.faces) {
  const loops = [face.vertices, ...(face.holes ?? [])];
  for (const loop of loops) {
    for (let i = 0; i < loop.length; i++) {
      const a = loop[i], b = loop[(i + 1) % loop.length];
      const key = [Math.min(a, b), Math.max(a, b)].join("/");
      edgeDirections.set(key, [...(edgeDirections.get(key) ?? []), a < b]);
    }
  }
  const faceOrigin = new Vector3(...solid.vertices[face.vertices[0]]);
  const world = index => new Vector3(...solid.vertices[index]);
  const first = world(face.vertices[1]).sub(faceOrigin).normalize();
  const normal = first.clone().cross(world(face.vertices[2]).sub(faceOrigin)).normalize();
  const second = normal.clone().cross(first);
  const projected = loops.map(loop => loop.map(index => {
    const delta = world(index).sub(faceOrigin);
    return new Vector2(delta.dot(first), delta.dot(second));
  }));
  const flattened = loops.flat();
  for (const triangle of ShapeUtils.triangulateShape(projected[0], projected.slice(1))) {
    const [a, b, c] = triangle.map(index => world(flattened[index]));
    const ordered = b.clone().sub(a).cross(c.clone().sub(a)).dot(normal) < 0 ? [a, c, b] : [a, b, c];
    solidTriangles.push(ordered.map(toWorld));
  }
}
assert.ok([...edgeDirections.values()].every(row => row.length === 2 && row[0] !== row[1]));
verifyThroughHoleTriangles(solidTriangles, solid.expectedVolume);
const forcedCap = [[1, 0, -1], [3, 0, -1], [3, 0, -3]].map(point => new Vector3(...point));
assert.throws(() => verifyThroughHoleTriangles([...solidTriangles, forcedCap], solid.expectedVolume));
assert.throws(() => verifyThroughHoleTriangles(solidTriangles.map(([a, b, c]) => [a, c, b]), solid.expectedVolume));
console.log("Three.js confirmed the open sheet center and through-hole solid volume without filling the cut");

const circular = fixture.circularTrims;
const [cx, cy, cz] = circular.center;
for (const trim of circular.cases) {
  const relative = new Vector3(...trim.end).sub(new Vector3(...circular.center));
  const radialDistance = Math.hypot(relative.x, relative.y);
  const onCircle = Math.hypot(relative.z, radialDistance - circular.radius) < 1e-6;
  assert.equal(onCircle, trim.segments !== null);
  if (!onCircle) continue;
  const sweep = trim.sweepTurns * Math.PI * 2;
  const oracle = new ArcCurve(cx, cy, circular.radius, 0, sweep, false);
  const points = oracle.getPoints(trim.segments);
  assert.ok(points[0].distanceTo(new Vector2(...circular.anchor)) < 1e-12);
  assert.ok(points.at(-1).distanceTo(new Vector2(...trim.end)) < 1e-12);
  const sagitta = (samples) => circular.radius - Math.hypot(
    (samples[0].x + samples[1].x) / 2 - cx, (samples[0].y + samples[1].y) / 2 - cy);
  assert.ok(sagitta(points) <= circular.deflection);
  assert.ok(sagitta(oracle.getPoints(trim.segments - 1)) > circular.deflection);
  if (trim.closed) assert.ok(Math.abs(ShapeUtils.area(points) - circular.diskPreviewArea) < 1e-12);
  assert.equal(cz, 0);
}
console.log("Three.js confirmed short, long and full circle trims, vertex errors and the chord-error budget");

const ellipse = fixture.ellipticTrims;
const [ex, ey, ez] = ellipse.center;
for (const trim of ellipse.cases) {
  const relative = new Vector3(...trim.end).sub(new Vector3(...ellipse.center));
  const onEllipse = Math.abs(relative.z) < 1e-6
    && Math.abs(Math.hypot(relative.x / ellipse.minorRadius, relative.y / ellipse.majorRadius) - 1) < 1e-6;
  assert.equal(onEllipse, trim.segments !== null);
  if (!onEllipse) continue;
  const sweep = trim.sweepTurns * Math.PI * 2;
  const oracle = new EllipseCurve(ex, ey, ellipse.majorRadius, ellipse.minorRadius, 0, sweep, false, Math.PI / 2);
  const points = oracle.getPoints(trim.segments);
  assert.ok(points[0].distanceTo(new Vector2(...ellipse.anchor)) < 1e-12);
  assert.ok(points.at(-1).distanceTo(new Vector2(...trim.end)) < 1e-12);
  for (let segment = 0; segment < trim.segments; segment++) {
    const chordMidpoint = points[segment].clone().lerp(points[segment + 1], 0.5);
    assert.ok(chordMidpoint.distanceTo(oracle.getPoint((segment + 0.5) / trim.segments)) <= ellipse.deflection);
  }
  if (trim.closed) assert.ok(Math.abs(ShapeUtils.area(points) - ellipse.diskPreviewArea) < 1e-12);
  assert.equal(ez, 0);
}
console.log("Three.js confirmed short, long and full ellipse trims in the native frame with bounded chord error");

const spline = fixture.splineTrim;
const referenceCurve = new NURBSCurve(spline.degree, spline.knots, spline.controls.map((point, index) => new Vector4(...point, spline.weights[index])));
const samples = (from, to, count) => Array.from({ length: count + 1 }, (_, index) =>
  referenceCurve.getPoint(from + (to - from) * index / count));
const closest = new Vector3();
for (const [from, to] of [[0, 1], spline.partialRange]) {
  const dense = samples(from, to, 1000);
  const sparse = samples(from, to, 30);
  const segments = sparse.slice(1).map((end, index) => new Line3(sparse[index], end));
  const maximum = Math.max(...dense.map(point => Math.min(...segments.map(segment =>
    segment.closestPointToPoint(point, true, closest).distanceTo(point)))));
  assert.ok(maximum < spline.deflection);
  assert.ok(dense.some(point => point.y < -0.5));
  assert.equal(dense.every(point => point.z === 0), true);
}
console.log("Three.js confirmed the weighted multi-span spline and its partial trim at the shared chord tolerance");

for (const sheet of fixture.axialSheets) {
  const [bottom, top] = sheet.height;
  const sweep = sheet.sweepTurns * Math.PI * 2;
  const slope = sheet.kind === "cone" ? Math.tan(sheet.halfAngle) : 0;
  const radius = z => sheet.radius ?? slope * z;
  const surface = (u, v, point) => {
    const z = bottom + (top - bottom) * v;
    return point.set(-radius(z) * Math.sin(sweep * u), radius(z) * Math.cos(sweep * u), z);
  };
  const geometry = new ParametricGeometry(surface, 48, 4);
  const position = geometry.getAttribute("position");
  const normals = geometry.getAttribute("normal");
  const index = geometry.getIndex();
  let measured = 0;
  for (let i = 0; i < index.count; i += 3) {
    const [a, b, c] = [i, i + 1, i + 2].map(j => new Vector3().fromBufferAttribute(position, index.getX(j)));
    measured += new Triangle(a, b, c).getArea();
  }
  const exact = sweep * (top - bottom) * (radius(bottom) + radius(top)) * Math.hypot(1, slope) / 2;
  assert.ok(Math.abs(measured - exact) / exact < 0.001, sheet.name);
  for (let i = 0; i < position.count; i++) {
    const point = new Vector3().fromBufferAttribute(position, i);
    const normal = new Vector3().fromBufferAttribute(normals, i);
    assert.ok(Math.abs(Math.hypot(point.x, point.y) - radius(point.z)) < 1e-6);
    assert.ok(normal.dot(new Vector3(point.x, point.y, 0).normalize()) > 0.99);
  }
  geometry.dispose();
}
console.log("Three.js confirmed quarter-cylinder and cone sheet positions, normals and surface areas");

const capTriangles = (points, center, reverse) => {
  const ring = [new Vector2(0, 0), ...points.map(({ x, y }) => new Vector2(x, y))];
  const vertices = [center, ...points];
  return ShapeUtils.triangulateShape(ring, []).map(triangle => {
    const [a, b, c] = triangle.map(i => vertices[i]);
    return reverse ? [a, c, b] : [a, b, c];
  });
};
const watertight = triangles => {
  const edges = new Map();
  for (const triangle of triangles) {
    for (let i = 0; i < 3; i++) {
      const first = triangle[i].toArray().join(",");
      const last = triangle[(i + 1) % 3].toArray().join(",");
      if (first === last) return false;
      const forward = first < last;
      const key = forward ? first + "|" + last : last + "|" + first;
      const direction = forward ? 1 : 2;
      const previous = edges.get(key) ?? 0;
      if (previous & direction) return false;
      edges.set(key, previous | direction);
    }
  }
  return [...edges.values()].every(value => value === 3);
};

const expanded = fixture.expandedAxialPreview;
const original = fixture.cappedAxialShell;
for (const capped of [original, fixture.doubleAxialShell, {
  ...original,
  radius: original.radius * expanded.radiusFactor,
  expectedVolume: original.expectedVolume * expanded.radiusFactor ** 2,
  subdivisions: expanded.subdivisions,
}]) {
  const arc = new ArcCurve(0, 0, capped.radius, Math.PI / 2, Math.PI / 2 + Math.PI * 2 * capped.sweepTurns, false);
  const patches = capped.sweepTurns > 0.25 ? 2 : 1;
  const rim = arc.getPoints(capped.subdivisions ?? 12 * patches);
  const base = rim.map(({ x, y }) => new Vector3(x, y, 0));
  const top = rim.map(({ x, y }) => new Vector3(x, y, capped.height));
  const sectorTriangles = [];
  for (let i = 0; i + 1 < rim.length; i++) {
    sectorTriangles.push([base[i], base[i + 1], top[i + 1]], [base[i], top[i + 1], top[i]]);
  }
  const radial = new Vector3(0, 0, 0);
  const highRadial = new Vector3(0, 0, capped.height);
  sectorTriangles.push([base[0], top[0], highRadial], [base[0], highRadial, radial]);
  sectorTriangles.push([top.at(-1), base.at(-1), radial], [top.at(-1), radial, highRadial]);
  const lowerCap = capTriangles(base, radial, true);
  const upperCap = capTriangles(top, highRadial, false);
  const closed = [...sectorTriangles, ...lowerCap, ...upperCap];
  assert.equal(watertight(closed), true);
  if (capped.subdivisions) {
    assert.equal(closed.length, expanded.triangles);
    assert.equal(2 * base.length + 2 * (base.length + 1) + 8, expanded.vertices);
  }
  if (patches === 2) {
    const absentPatch = sectorTriangles.filter((_, index) => index < 24 || index >= 48);
    assert.equal(watertight([...absentPatch, ...lowerCap, ...upperCap]), false);
  }
  assert.equal(watertight([...sectorTriangles, ...lowerCap]), false);
  const independentCap = arc.getPoints(15).map(({ x, y }) => new Vector3(x, y, capped.height));
  assert.equal(watertight([...sectorTriangles, ...lowerCap, ...capTriangles(independentCap, highRadial, false)]), false);
  const cappedVolume = closed.reduce((sum, [a, b, c]) => sum + a.dot(b.clone().cross(c)) / 6, 0);
  assert.ok(Math.abs(cappedVolume - capped.expectedVolume) < capped.expectedVolume * 0.02);
}
console.log("Three.js confirmed shared-rim closure and volume for one curved face, two curved faces and the expanded 86-vertex preview, and rejected open or mismatched boundaries");

const join = fixture.cylinderConeShell;
function joinedAxialMesh(lowerDivisions, upperDivisions) {
  const rim = (height, radius, divisions) => new ArcCurve(0, 0, radius, Math.PI / 2, Math.PI / 2 + join.sweepTurns * Math.PI * 2, false)
    .getPoints(divisions).map(({ x, y }) => new Vector3(x, y, height));
  const lower = rim(0, join.radius, lowerDivisions);
  const lowerJoint = rim(1, join.radius, lowerDivisions);
  const upperJoint = rim(1, join.radius, upperDivisions);
  const upper = rim(join.height, join.radius * join.height, upperDivisions);
  const sides = (bottom, top) => bottom.slice(1).flatMap((b, i) => [[bottom[i], b, top[i + 1]], [bottom[i], top[i + 1], top[i]]]);
  const bottomPole = new Vector3(0, 0, 0);
  const jointPole = new Vector3(0, 0, 1);
  const upperPole = new Vector3(0, 0, join.height);
  const radial = (bottom, top, from, to) => [
    [bottom[0], top[0], to], [bottom[0], to, from],
    [top.at(-1), bottom.at(-1), from], [top.at(-1), from, to],
  ];
  return [
    ...sides(lower, lowerJoint), ...sides(upperJoint, upper),
    ...radial(lower, lowerJoint, bottomPole, jointPole), ...radial(upperJoint, upper, jointPole, upperPole),
    ...capTriangles(lower, bottomPole, true), ...capTriangles(upper, upperPole, false),
  ];
}
assert.equal(watertight(joinedAxialMesh(4, 5)), false);
const joined = joinedAxialMesh(5, 5);
assert.equal(watertight(joined), true);
const joinedVolume = joined.reduce((sum, [a, b, c]) => sum + a.dot(b.clone().cross(c)) / 6, 0);
assert.ok(Math.abs(joinedVolume - join.expectedVolume) < join.expectedVolume * 0.02);
console.log("Three.js confirmed matching cylinder/cone rims repair incompatible subdivisions");

const periodic = fixture.periodicCylinder;
const height = periodic.height[1] - periodic.height[0];
const rawSide = new CylinderGeometry(periodic.radius, periodic.radius, height, periodic.subdivisions, 1, true);
const periodicSide = mergeVertices(rawSide.deleteAttribute("uv"));
const attributes = periodicSide.getAttribute("position");
const points = Array.from({ length: attributes.count }, (_, index) => new Vector3().fromBufferAttribute(attributes, index));
const sideIndices = Array.from(periodicSide.getIndex().array);
const sideTriangles = [];
for (let index = 0; index < sideIndices.length; index += 3) {
  sideTriangles.push(sideIndices.slice(index, index + 3).map(ordinal => points[ordinal]));
}
assert.equal(rawSide.getAttribute("position").count, periodic.sideVertices + 2);
assert.equal(points.length, periodic.sideVertices);
assert.equal(new Set(sideIndices).size, points.length);
const disks = [-1, 1].map(normal => {
  const rim = points.filter(point => Math.sign(point.y) === normal)
    .sort((a, b) => Math.atan2(a.z, a.x) - Math.atan2(b.z, b.x));
  assert.equal(rim.length, periodic.subdivisions);
  return ShapeUtils.triangulateShape(rim.map(point => new Vector2(point.x, point.z)), []).map(face => {
    const [a, b, c] = face.map(index => rim[index]);
    return b.clone().sub(a).cross(c.clone().sub(a)).y * normal > 0 ? [a, b, c] : [a, c, b];
  });
});
const closedPeriodic = [...sideTriangles, ...disks.flat()];
assert.equal(2 * points.length, periodic.solidVertices);
assert.equal(closedPeriodic.length, periodic.solidTriangles);
assert.equal(watertight(closedPeriodic), true);
assert.equal(watertight([...sideTriangles, ...disks[0]]), false);
const periodicVolume = closedPeriodic.reduce((sum, [a, b, c]) => sum + a.dot(b.clone().cross(c)) / 6, 0);
const analyticalVolume = Math.PI * periodic.radius ** 2 * height;
assert.ok(Math.abs(periodicVolume - analyticalVolume) < analyticalVolume * 0.02);
console.log("Three.js confirmed a single indexed periodic seam, 96 preview vertices, and closed-cylinder volume");
