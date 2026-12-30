import { expect, test } from "bun:test";
import * as THREE from "three";
import { buildIconCamera, iconRenderCameraPose } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-render-camera/🔭️frustum.json";

for (const sample of fixture.cases) test(sample.id, () => {
  const minimum = new THREE.Vector3().fromArray(sample.minimum), maximum = new THREE.Vector3().fromArray(sample.maximum);
  const size = maximum.clone().sub(minimum), center = maximum.clone().add(minimum).multiplyScalar(0.5);
  const mesh = new THREE.Mesh(new THREE.BoxGeometry(size.x, size.y, size.z));
  mesh.position.copy(center); mesh.updateMatrixWorld(true);
  const request = { assetUrl: "mesh://box", width: 256, height: 256, format: "svg" as const, fit: { enabled: true, padding: 1.25 }, camera: { position: sample.position as [number,number,number], target: sample.target as [number,number,number], zoom: 1, fov: 50, projection: sample.projection as "perspective" | "orthographic" } };
  const pose = iconRenderCameraPose(request, mesh);
  const camera = buildIconCamera(request, pose) as THREE.PerspectiveCamera | THREE.OrthographicCamera;
  camera.updateMatrixWorld(true);
  const frustum = new THREE.Frustum().setFromProjectionMatrix(new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse));
  for (const x of [minimum.x, maximum.x]) for (const y of [minimum.y, maximum.y]) for (const z of [minimum.z, maximum.z]) expect(frustum.containsPoint(new THREE.Vector3(x, y, z))).toBe(true);
  expect(camera.far).toBeGreaterThanOrEqual(10_000);
  mesh.geometry.dispose();
});

test("manual camera retains its established far plane", () => {
  const request = { assetUrl: "mesh://box", width: 256, height: 256, format: "svg" as const, fit: { enabled: false }, camera: { position: [0, -30000, 0] as [number, number, number], target: [0, 0, 0] as [number, number, number], zoom: 1, projection: "orthographic" as const } };
  expect((buildIconCamera(request) as THREE.OrthographicCamera).far).toBe(10_000);
});
