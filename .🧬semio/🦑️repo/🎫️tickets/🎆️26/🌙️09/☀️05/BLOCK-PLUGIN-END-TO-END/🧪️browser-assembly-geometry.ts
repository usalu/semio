import assert from "node:assert/strict";
import { Mesh, Quaternion, Vector3, type Object3D } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";

export const assemblyFormats = ["glb", "obj", "ply", "stl"] as const;
export type AssemblyFormat = (typeof assemblyFormats)[number];
export type AssemblyPose = {
  readonly worldPosition: readonly number[];
  readonly rotation: readonly number[];
  readonly scale: readonly number[];
};

function posedTriangle(vertices: readonly number[], pose: AssemblyPose, format: AssemblyFormat): Vector3[] {
  assert.equal(vertices.length, 9);
  for (const [vector, length] of [[pose.worldPosition, 3], [pose.rotation, 4], [pose.scale, 3]] as const) {
    assert.equal(vector.length, length);
    assert.ok(vector.every(Number.isFinite));
  }
  const position = new Vector3().fromArray(pose.worldPosition);
  const rotation = new Quaternion().fromArray(pose.rotation).normalize();
  const scale = new Vector3().fromArray(pose.scale);
  return [0, 3, 6].map(index => {
    const [x, y, z] = vertices.slice(index, index + 3);
    const world = new Vector3(x, -z, y).multiply(scale).applyQuaternion(rotation).add(position);
    if (format === "glb" || format === "obj") return new Vector3(world.x, world.z, -world.y);
    return format === "stl" ? world.multiplyScalar(1000) : world;
  });
}

async function parseAssembly(format: AssemblyFormat, bytes: Uint8Array): Promise<Object3D> {
  const binary = Uint8Array.from(bytes).buffer;
  if (format === "glb") {
    globalThis.ProgressEvent ??= class extends Event {} as typeof ProgressEvent;
    return (await new GLTFLoader().parseAsync(binary, "")).scene;
  }
  if (format === "obj") return new OBJLoader().parse(new TextDecoder().decode(bytes));
  return new Mesh(format === "stl" ? new STLLoader().parse(binary) : new PLYLoader().parse(binary));
}

function sameTriangle(actual: Vector3[], expected: Vector3[], tolerance: number): boolean {
  const near = (left: Vector3, right: Vector3) => left.distanceToSquared(right) <= tolerance ** 2;
  for (let first = 0; first < 3; first++) {
    if (!near(actual[0]!, expected[first]!)) continue;
    const second = (first + 1) % 3, third = (first + 2) % 3;
    if ((near(actual[1]!, expected[second]!) && near(actual[2]!, expected[third]!)) ||
        (near(actual[1]!, expected[third]!) && near(actual[2]!, expected[second]!))) return true;
  }
  return false;
}

export async function assertSelectedAssemblyTriangle(
  format: AssemblyFormat,
  exported: Uint8Array,
  pose: AssemblyPose,
  selected: readonly number[],
  unselected: readonly number[],
): Promise<void> {
  const expected = posedTriangle(selected, pose, format);
  const previous = posedTriangle(unselected, pose, format);
  const tolerance = format === "stl" ? 0.02 : 0.00002;
  assert.ok(!sameTriangle(expected, previous, tolerance), "The two fixture representations must have distinct posed geometry");

  const root = await parseAssembly(format, exported);
  root.updateMatrixWorld(true);
  let selectedFaces = 0, unselectedFaces = 0;
  const triangle = [new Vector3(), new Vector3(), new Vector3()];
  root.traverse(object => {
    if (!(object instanceof Mesh)) return;
    const positions = object.geometry.getAttribute("position"), indices = object.geometry.getIndex();
    if (!positions) return;
    for (let at = 0; at + 2 < (indices?.count ?? positions.count); at += 3) {
      for (let corner = 0; corner < 3; corner++) {
        const index = indices ? indices.getX(at + corner) : at + corner;
        triangle[corner]!.fromBufferAttribute(positions, index).applyMatrix4(object.matrixWorld);
      }
      if (sameTriangle(triangle, expected, tolerance)) selectedFaces++;
      if (sameTriangle(triangle, previous, tolerance)) unselectedFaces++;
    }
  });
  assert.equal(selectedFaces, 1, `${format}: assembly must contain one face of the selected representation at its placed transform`);
  assert.equal(unselectedFaces, 0, `${format}: assembly must omit the former representation at that transform`);
}
