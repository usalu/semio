// 🔮️ Independent Three.js oracle for the operation fixture: rebuilds the expected shapes and compares volume, area and bounds.
import { readFileSync } from "node:fs";
import { BoxGeometry, ConeGeometry, CylinderGeometry, ExtrudeGeometry, Shape, SphereGeometry, TorusGeometry, Vector3 } from "three";
import { ConvexGeometry } from "three/examples/jsm/geometries/ConvexGeometry.js";

const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/operations.json", import.meta.url), "utf8"));

function triangles(geometry) {
  const position = geometry.getAttribute("position");
  const index = geometry.getIndex();
  const count = index ? index.count : position.count;
  const at = (i) => new Vector3().fromBufferAttribute(position, index ? index.getX(i) : i);
  return Array.from({ length: count / 3 }, (_, t) => [at(t * 3), at(t * 3 + 1), at(t * 3 + 2)]);
}

function measure(list) {
  let volume = 0;
  let area = 0;
  const min = new Vector3(Infinity, Infinity, Infinity);
  const max = new Vector3(-Infinity, -Infinity, -Infinity);
  for (const [a, b, c] of list) {
    const normal = new Vector3().subVectors(b, a).cross(new Vector3().subVectors(c, a));
    area += normal.length() / 2;
    volume += a.dot(normal) / 6;
    for (const point of [a, b, c]) {
      min.min(point);
      max.max(point);
    }
  }
  return { volume, area, min: min.toArray(), max: max.toArray() };
}

const hull = (points) => triangles(new ConvexGeometry(points.map((p) => new Vector3(...p))));
const box = ([x, y, z], center = [0, 0, 0]) => triangles(new BoxGeometry(x, y, z).translate(...center));

function build(spec) {
  switch (spec.shape) {
    case "box": {
      const list = box(spec.size, spec.center);
      if (!spec.without) return list;
      const direction = new Vector3(...spec.without);
      return list.filter(([a, b, c]) => new Vector3().subVectors(b, a).cross(new Vector3().subVectors(c, a)).normalize().dot(direction) < 0.99);
    }
    case "cross": {
      const list = [];
      for (let axis = 0; axis < 3; axis += 1) {
        for (const sign of [-1, 1]) {
          const size = [spec.core, spec.core, spec.core];
          const center = [0, 0, 0];
          size[axis] = spec.arm;
          center[axis] = (sign * (spec.core + spec.arm)) / 2;
          const inner = new Vector3();
          inner.setComponent(axis, -sign);
          list.push(...build({ shape: "box", size, center, without: inner.toArray() }));
        }
      }
      return list;
    }
    case "chamfered-box": {
      const half = spec.size.map((s) => s / 2);
      const points = [];
      for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) {
        const corner = [x, y, z].map((s, i) => s * half[i]);
        for (let flush = 0; flush < 3; flush += 1) points.push(corner.map((c, i) => (i === flush ? c : c - Math.sign(c) * spec.amount)));
      }
      return hull(points);
    }
    case "cut-box-edge": {
      const points = [];
      for (const x of [-0.5, 0.5]) for (const y of [-0.5, 0.5]) for (const z of [-0.5, 0.5]) {
        if (x > 0 && y > 0) points.push([x - spec.amount, y, z], [x, y - spec.amount, z]);
        else points.push([x, y, z]);
      }
      return hull(points);
    }
    case "hull":
      return hull(spec.points);
    case "cylinder":
      return triangles(new CylinderGeometry(spec.radius, spec.radius, spec.height, spec.segments));
    case "cone":
      return triangles(new ConeGeometry(spec.radius, spec.height, spec.segments));
    case "sphere":
      return triangles(new SphereGeometry(spec.radius, spec.segments, spec.rings));
    case "torus":
      return triangles(new TorusGeometry(spec.radius, spec.tube, spec.rings, spec.segments).rotateX(-Math.PI / 2));
    case "prism":
    case "tube": {
      const shape = new Shape();
      if (spec.shape === "prism") {
        spec.profile.forEach(([z, y], i) => (i ? shape.lineTo(z, y) : shape.moveTo(z, y)));
        return triangles(new ExtrudeGeometry(shape, { depth: spec.depth, bevelEnabled: false }).translate(0, 0, -spec.depth / 2).rotateY(-Math.PI / 2));
      }
      const ring = (radius) => Array.from({ length: spec.segments }, (_, i) => [radius * Math.cos((i * 2 * Math.PI) / spec.segments), radius * Math.sin((i * 2 * Math.PI) / spec.segments)]);
      ring(spec.radius).forEach(([x, y], i) => (i ? shape.lineTo(x, y) : shape.moveTo(x, y)));
      const hole = new Shape();
      ring(spec.inner).reverse().forEach(([x, y], i) => (i ? hole.lineTo(x, y) : hole.moveTo(x, y)));
      shape.holes.push(hole);
      return triangles(new ExtrudeGeometry(shape, { depth: spec.height, bevelEnabled: false }).translate(0, 0, -spec.height / 2).rotateX(-Math.PI / 2));
    }
    default:
      throw new Error(`unknown oracle shape ${spec.shape}`);
  }
}

const failures = [];
let checked = 0;
for (const entry of [...fixture.cases, ...fixture.primitives]) {
  if (!entry.oracle) continue;
  checked += 1;
  const held = measure(build(entry.oracle));
  const expected = entry.expected ?? entry;
  const name = entry.name ?? entry.kind;
  for (const key of ["volume", "area", "min", "max"]) {
    if (expected[key] === undefined) continue;
    if (key === "volume" && expected.closed === false) continue;
    const pairs = Array.isArray(expected[key]) ? expected[key].map((v, i) => [v, held[key][i]]) : [[expected[key], held[key]]];
    if (pairs.some(([want, got]) => Math.abs(want - got) > fixture.tolerance)) failures.push(`${name}: ${key} fixture ${expected[key]} oracle ${held[key]}`);
  }
}
if (failures.length) {
  console.error(failures.join("\n"));
  process.exit(1);
}
console.log(`three.js oracle agrees on ${checked} fixture shapes`);
