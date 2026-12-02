import assert from "node:assert/strict";

type Point = [number, number];
type Face = { outer: Point[]; holes: Point[][] };
const [modulePath, fixturePath] = Bun.argv.slice(2);
const fixture = JSON.parse(await Bun.file(fixturePath).text());
const wall = fixture.walls.find(row => Array.isArray(row.uniform_scales));
const module = await WebAssembly.compile(await Bun.file(modulePath).arrayBuffer());
const imports = Object.groupBy(WebAssembly.Module.imports(module), entry => entry.module);
const handlers = Object.fromEntries(Object.entries(imports).map(([namespace, entries]) => [namespace, Object.fromEntries(entries!.map(entry => {
  assert.equal(entry.kind, "function");
  return [entry.name, () => { throw Error(`Unexpected pure mesh import ${entry.module} ${entry.name}`); }];
}))]));
const { memory, cabi_realloc, bim_mesh_probe } = new WebAssembly.Instance(module, handlers).exports as {
  memory: WebAssembly.Memory;
  cabi_realloc: (pointer: number, old: number, alignment: number, size: number) => number;
  bim_mesh_probe: (result: number, left: number, right: number, leftCurve: number, rightCurve: number, length: number, base: number, tolerance: number) => void;
};
const allocate = (size: number, alignment = 8) => cabi_realloc(0, 0, alignment, size);
const data = () => new DataView(memory.buffer);
const u32 = (offset: number) => data().getUint32(offset, true);
const floats = (pointer: number, values: number[]) => values.forEach((value, index) => data().setFloat64(pointer + 8 * index, value, true));
const header = (at: number, length: number, address: number) => [length, address, length].forEach((value, index) => data().setUint32(at + 4 * index, value, true));
const ring = (pointer: number, points: Point[], scale: number) => {
  const coordinates = allocate(points.length * 16);
  floats(coordinates, points.flatMap(point => point.map(value => value * scale)));
  header(pointer, points.length, coordinates);
};
const face = (row: Face, scale: number) => {
  const address = allocate(24, 4);
  ring(address, row.outer, scale);
  const holes = allocate(row.holes.length * 12, 4);
  row.holes.forEach((hole, index) => ring(holes + index * 12, hole, scale));
  header(address + 12, row.holes.length, holes);
  return address;
};
const difference = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1]];
const start = wall.axis.start as Point;
const end = wall.axis.end as Point;
const [dx, dy] = difference(end, start);
const bulge = wall.axis.bulge;
const sweep = 4 * Math.atan(bulge);
const chord = Math.hypot(dx, dy);
const radius = chord / (2 * Math.sin(sweep / 2));
const normal = (1 - bulge * bulge) / (4 * bulge);
const center: Point = [(start[0] + end[0]) / 2 - dy * normal, (start[1] + end[1]) / 2 + dx * normal];
const curve = (inner: number, scale: number) => {
  const factor = (radius - inner) / radius;
  const address = allocate(40);
  floats(address, [start, end].flatMap(point => difference(point, center).map((value, index) => (center[index] + factor * value) * scale)).concat(bulge));
  return address;
};

const counts = [];
for (const scale of wall.uniform_scales as number[]) {
  const output = allocate(36, 4);
  bim_mesh_probe(output, face(wall.left_face, scale), face(wall.right_face, scale), curve(wall.left, scale), curve(-wall.right, scale), wall.axis_length * scale, wall.base_z * scale, wall.tolerance * scale);
  const positions = u32(output + 4);
  const vertexCount = u32(output + 8);
  const indices = u32(output + 28);
  const triangles = u32(output + 32);
  assert.ok(vertexCount > 0 && triangles > 0 && triangles < 200000 && positions + vertexCount * 24 < memory.buffer.byteLength && indices + triangles * 12 < memory.buffer.byteLength);
  const vertex = (index: number): Point => {
    assert.ok(index < vertexCount);
    return [data().getFloat64(positions + index * 24, true) - center[0] * scale, data().getFloat64(positions + index * 24 + 8, true) - center[1] * scale];
  };
  const radii = [radius - wall.left, radius + wall.right].map(value => value * scale);
  const max = [0, 0];
  for (let at = 0; at < triangles; at++) {
    const corners = [0, 1, 2].map(corner => vertex(u32(indices + 12 * at + 4 * corner)));
    for (let corner = 0; corner < 3; corner++) {
      const a = corners[corner];
      const b = corners[(corner + 1) % 3];
      radii.forEach((radius, index) => {
        if (Math.abs(Math.hypot(...a) - radius) <= 1e-9 * scale && Math.abs(Math.hypot(...b) - radius) <= 1e-9 * scale) max[index] = Math.max(max[index], radius - Math.hypot((a[0] + b[0]) / 2, (a[1] + b[1]) / 2));
      });
    }
  }
  console.log(JSON.stringify({ scale, triangles, sagitta: max, tolerance: wall.tolerance * scale }));
  counts.push({ triangles, passed: max.every(chord => chord > 0 && chord <= wall.tolerance * scale * (1 + 1e-8)) });
}
assert.ok(counts.every(count => count.passed && count.triangles === counts[0].triangles), JSON.stringify(counts));
