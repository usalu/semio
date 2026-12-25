// 🔮️ three.js side of the oracle: `write` produces its STL/OBJ files, `read` checks ours.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import assert from "node:assert/strict";

const [mode, dir, fixturesPath, repo] = process.argv.slice(2);
const require = createRequire(join(repo, "package.json"));
const load = (id) => import(pathToFileURL(require.resolve(id)).href);
const THREE = await load("three");
const { STLExporter } = await load("three/examples/jsm/exporters/STLExporter.js");
const { OBJExporter } = await load("three/examples/jsm/exporters/OBJExporter.js");
const { STLLoader } = await load("three/examples/jsm/loaders/STLLoader.js");
const { OBJLoader } = await load("three/examples/jsm/loaders/OBJLoader.js");

const fixtures = JSON.parse(readFileSync(fixturesPath, "utf8"));
const { positions, indices, volume } = fixtures.tetrahedron;
const corners = indices.flatMap((i) => positions.slice(3 * i, 3 * i + 3));

if (mode === "write") {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.Float32BufferAttribute(corners, 3));
  const mesh = new THREE.Mesh(geometry);
  writeFileSync(join(dir, "three-binary.stl"), Buffer.from(new STLExporter().parse(mesh, { binary: true }).buffer));
  writeFileSync(join(dir, "three-ascii.stl"), new STLExporter().parse(mesh));
  writeFileSync(join(dir, "three.obj"), new OBJExporter().parse(mesh));
} else {
  const points = (g) => Array.from((g.index ? g.toNonIndexed() : g).getAttribute("position").array);
  const stl = (name) => {
    const bytes = readFileSync(join(dir, name));
    return points(new STLLoader().parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength)));
  };
  const obj = (name) => points(new OBJLoader().parse(readFileSync(join(dir, name), "utf8")).children[0].geometry);
  const signedVolume = (p) => {
    let sum = 0;
    for (let i = 0; i < p.length; i += 9) {
      const [a, b, c] = [0, 3, 6].map((o) => new THREE.Vector3(...p.slice(i + o, i + o + 3)));
      sum += a.dot(b.cross(c)) / 6;
    }
    return sum;
  };
  for (const got of [stl("ours-binary.stl"), stl("ours-ascii.stl"), obj("ours.obj")]) {
    assert.deepEqual(got, corners);
    assert.ok(Math.abs(signedVolume(got) - volume) < 1e-6);
  }
  const triangles = obj("ours-polygon.obj");
  let area = 0;
  for (let i = 0; i < triangles.length; i += 9) area += new THREE.Triangle(...[0, 3, 6].map((o) => new THREE.Vector3(...triangles.slice(i + o, i + o + 3)))).getArea();
  assert.ok(Math.abs(area - fixtures.polygon.area) < 1e-9);
  const outline = fixtures.polygon.obj.split("\n").filter((l) => l.startsWith("v ")).map((l) => new THREE.Vector2(...l.split(" ").slice(1, 3).map(Number)));
  assert.equal(THREE.ShapeUtils.triangulateShape(outline, []).length, triangles.length / 9);
  assert.ok(Math.abs(Math.abs(THREE.ShapeUtils.area(outline)) - area) < 1e-9);
  const [x, y, z, qx, qy, qz, qw] = fixtures.placement.pose;
  const matrix = new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion(qx, qy, qz, qw), new THREE.Vector3(1, 1, 1));
  const world = JSON.parse(readFileSync(join(dir, "ours-world.json"), "utf8"));
  for (let i = 0; i < positions.length; i += 3) {
    const v = new THREE.Vector3(...positions.slice(i, i + 3)).applyMatrix4(matrix);
    [v.x, v.y, v.z].forEach((c, k) => assert.ok(Math.abs(c - world[i + k]) < 1e-9));
  }
  console.log("three.js oracle: ok");
}
