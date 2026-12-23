import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { Mesh, type BufferGeometry, type Object3D } from "three";
import { ioEntries } from "../🟦️.ts";
import { describe, expect, it } from "../../../../../../../../../../../🧪️tests/🗿️artifact-runner/🟦️.ts";

/** 🔭️ Three.js reads the files the Rust exporter committed (see `the_committed_exports_are_current`) and must find the fixture's surface. */
const here = dirname(fileURLToPath(import.meta.url));
const fixtures = join(here, "🧫️fixtures");
const scene = JSON.parse(readFileSync(join(fixtures, "exchange.json"), "utf8")) as { objects: { position: number[]; scale: number[]; positions: number[][] }[] };

const read = (name: string): ArrayBuffer => new Uint8Array(readFileSync(join(fixtures, "exchange", name))).buffer;
const text = (name: string): string => readFileSync(join(fixtures, "exchange", name), "utf8");
const key = (point: number[]): string => point.map((value) => (Math.round(value * 1000) / 1000 + 0).toString()).join(",");
const expected = [...new Set(scene.objects.flatMap((object) => object.positions.map((point) => key(point.map((value, axis) => object.position[axis]! + object.scale[axis]! * value)))))].sort();

function surface(geometries: BufferGeometry[]): { points: string[]; triangles: number } {
  const points = new Set<string>();
  let triangles = 0;
  for (const geometry of geometries) {
    const positions = geometry.getAttribute("position");
    for (let index = 0; index < positions.count; index += 1) points.add(key([positions.getX(index), positions.getY(index), positions.getZ(index)]));
    triangles += (geometry.index?.count ?? positions.count) / 3;
  }
  return { points: [...points].sort(), triangles };
}

/** 🌳️ Every mesh geometry of a loaded tree, moved into world space. */
function geometries(root: Object3D): BufferGeometry[] {
  const found: BufferGeometry[] = [];
  root.updateMatrixWorld(true);
  root.traverse((node) => {
    if (node instanceof Mesh) found.push((node.geometry as BufferGeometry).clone().applyMatrix4(node.matrixWorld));
  });
  return found;
}

describe("lowpoly exports read by the Three.js loaders", () => {
  it("OBJ", () => {
    expect(JSON.stringify(surface(geometries(new OBJLoader().parse(text("scene.obj")))))).toBe(JSON.stringify({ points: expected, triangles: 16 }));
  });
  it("PLY text and binary", () => {
    for (const file of ["scene.ply", "scene-binary.ply"]) expect(JSON.stringify(surface([new PLYLoader().parse(read(file))]))).toBe(JSON.stringify({ points: expected, triangles: 16 }));
  });
  it("STL text and binary", () => {
    for (const file of ["scene.stl", "scene-binary.stl"]) expect(JSON.stringify(surface([new STLLoader().parse(read(file))]))).toBe(JSON.stringify({ points: expected, triangles: 16 }));
  });
  it("GLB", async () => {
    const loaded = await new GLTFLoader().parseAsync(read("scene.glb"), "");
    expect(JSON.stringify(surface(geometries(loaded.scene)))).toBe(JSON.stringify({ points: expected, triangles: 16 }));
  });
});

describe("lowpoly io rows", () => {
  it("mirrors the parity fixture the Rust registration is checked against", () => {
    const fixture = JSON.parse(readFileSync(join(fixtures, "📇️descriptor-parity.json"), "utf8")) as { entries: unknown[] };
    expect(ioEntries).toEqual(fixture.entries);
  });
});
