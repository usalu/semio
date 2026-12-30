/** 📍️ Every connection point of the example lies on its mesh: Three.js loads the GLB and measures, independently of the editor. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import { Mesh, Triangle, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";

const here = dirname(fileURLToPath(import.meta.url));
const text = readFileSync(join(here, "../../🖼️assets/🌲️hexagonal-cut-concrete-forest/🗣️.dsl.semio"), "utf8");
const meshFile = join(here, "../".repeat(13), "🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb");

async function triangles(): Promise<Triangle[]> {
  const bytes = readFileSync(meshFile);
  const gltf = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
  const result: Triangle[] = [];
  gltf.scene.updateMatrixWorld(true);
  gltf.scene.traverse((node) => {
    if (!(node instanceof Mesh)) return;
    const positions = node.geometry.getAttribute("position");
    const index = node.geometry.getIndex();
    const corner = (at: number) => {
      const point = new Vector3().fromBufferAttribute(positions, index ? index.getX(at) : at).applyMatrix4(node.matrixWorld);
      return new Vector3(point.x, -point.z, point.y);
    };
    for (let at = 0; at < (index?.count ?? positions.count); at += 3) result.push(new Triangle(corner(at), corner(at + 1), corner(at + 2)));
  });
  return result;
}

describe("hexagonal-cut-concrete-forest-left connection points", () => {
  it("sit on the surface of the part", async () => {
    const surface = await triangles();
    const points = [...text.matchAll(/^ {2}(v\d+) \S+ @(\S+) \^/gm)];
    expect(points.length).toBe(11);
    const closest = new Vector3();
    for (const [, id, position] of points) {
      const point = new Vector3(...(position!.split(",").map(Number) as [number, number, number]));
      const distance = Math.min(...surface.map((triangle) => triangle.closestPointToPoint(point, closest).distanceTo(point)));
      expect({ id, onPart: distance < 0.02 }).toEqual({ id, onPart: true });
    }
  });
});
