import { expect, test } from "bun:test";
import * as THREE from "three";
import { viewFaces, type View } from "../../🖋️drawing/🔭️view/🟦️.ts";

test("edge-on triangles do not acquire a paint through determinant rounding", async () => {
  const points = [[0.1, 0.1, 0], [0.1, 0.4, 0], [0.1, 0.9, 0.5], [0.1, 0.1, 0], [0.1, 0.4, 0], [0.100000001, 0.9, 0.5]];
  const cross = (start: number) => {
    const [a, b, c] = points.slice(start, start + 3).map((point) => new THREE.Vector3(...point as [number, number, number]));
    return new THREE.Vector3().crossVectors(b!.clone().sub(a!), c!.clone().sub(a!)).z;
  };
  expect(cross(0)).toBe(0);
  expect(cross(3)).not.toBe(0);
  const material = new THREE.MeshBasicMaterial({ side: THREE.DoubleSide });
  const view = {
    model: { count: 2, corners: Float64Array.from(points.flat()), normals: new Float64Array(6), slots: new Int32Array(2), materials: new Int32Array(2), tints: [] },
    primitives: [{ object: new THREE.Mesh(undefined, material), layer: "" }],
    layers: { place: () => ({ target: 0, opacity: 1 }) },
    camera: new THREE.Camera(), width: 180, height: 120, drawing: {},
    painter: { facet: () => 0xffffff }, textures: [], slices: { due: () => false },
  } as unknown as View;
  const faces = await viewFaces(view);
  expect(faces.facing[0]).toBe(0);
  expect(faces.paint[0]).toBe(-1);
  expect(faces.facing[1]).not.toBe(0);
  expect(faces.paint[1]).toBe(0);
});

test("small off-center triangles remain visible at large coordinates", async () => {
  const { camera: position, points, expectedFacing, expectedPaint } = await import("./small-face.json");
  for (const camera of [new THREE.OrthographicCamera(-1, 1, 1, -1, 0.1, 10), new THREE.PerspectiveCamera(90, 1, 0.1, 10)]) {
    camera.position.fromArray(position);
    camera.updateMatrixWorld(true);
    const [a, b, c] = points.map((point) => new THREE.Vector3(...point as [number, number, number]).project(camera));
    const oracle = new THREE.Vector3().crossVectors(b!.clone().sub(a!), c!.clone().sub(a!)).z;
    expect(Math.sign(oracle)).toBe(expectedFacing);
    const material = new THREE.MeshBasicMaterial({ side: THREE.DoubleSide });
    const view = {
      model: { count: 1, corners: Float64Array.from(points.flat()), normals: new Float64Array(3), slots: new Int32Array(1), materials: new Int32Array(1), tints: [] },
      primitives: [{ object: new THREE.Mesh(undefined, material), layer: "" }],
      layers: { place: () => ({ target: 0, opacity: 1 }) },
      camera, width: 180, height: 120, drawing: {},
      painter: { facet: () => 0xffffff }, textures: [], slices: { due: () => false },
    } as unknown as View;
    const faces = await viewFaces(view);
    expect(Math.sign(faces.facing[0]!)).toBe(expectedFacing);
    expect(faces.paint[0]).toBe(expectedPaint);
    expect(faces.outlines.length).toBe(9);
  }
});
