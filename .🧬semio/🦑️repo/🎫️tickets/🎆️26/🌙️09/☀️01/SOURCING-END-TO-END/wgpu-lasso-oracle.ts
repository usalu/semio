import { strict as assert } from "node:assert";
import { PerspectiveCamera, Quaternion, Vector3 } from "three";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🪢️lasso-polygon.json" with { type: "json" };

type Vec3 = readonly number[];
type Bounds = { minX: number; minY: number; maxX: number; maxY: number };
type Scene = {
  rect: readonly number[];
  liveCamera: { position: Vec3; target: Vec3; up: Vec3; fov: number; projection: { mode: { kind: string } }; viewport: readonly number[] } | null;
  meshes: { id: string; bboxMin: Vec3 | null; bboxMax: Vec3 | null }[];
  instances: { interactionId: string; meshId: string; position?: Vec3; rotation?: readonly number[]; scale?: Vec3 }[];
};

export function lassoWitness(scene: Scene) {
  const c = scene.liveCamera;
  assert.ok(c && c.projection.mode.kind === "perspective", "Lasso oracle requires a live perspective camera");
  const [x, y, width, height] = c.viewport;
  const [rectX, rectY, rectWidth, rectHeight] = scene.rect;
  assert.ok([x, y, width, height, c.fov, ...c.position, ...c.target, ...c.up].every(Number.isFinite) && width! > 0 && height! > 0 && c.fov > 0 && c.fov < 180, "Invalid live camera viewport");
  const camera = new PerspectiveCamera(c.fov, width! / height!, 0.01, 100000);
  camera.position.fromArray(c.position as number[]);
  camera.up.fromArray(c.up as number[]);
  camera.lookAt(new Vector3().fromArray(c.target as number[]));
  camera.updateMatrixWorld();
  const bounds: Record<string, Bounds> = {};
  for (const instance of scene.instances) {
    if (!instance.interactionId) continue;
    const mesh = scene.meshes.find(m => m.id === instance.meshId);
    assert.ok(mesh?.bboxMin?.length === 3 && mesh.bboxMax?.length === 3, `Missing mesh bounds for ${instance.meshId}`);
    const rotation = new Quaternion().fromArray((instance.rotation ?? [0, 0, 0, 1]) as number[]);
    const position = new Vector3().fromArray((instance.position ?? [0, 0, 0]) as number[]);
    const scale = new Vector3().fromArray((instance.scale ?? [1, 1, 1]) as number[]);
    const b = bounds[instance.interactionId] ??= { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
    for (let mask = 0; mask < 8; mask++) {
      const p = new Vector3(...[0, 1, 2].map(axis => (mask & (1 << axis) ? mesh.bboxMax! : mesh.bboxMin!)[axis]!) as [number, number, number]);
      p.multiply(scale).applyQuaternion(rotation).add(position);
      const depth = p.clone().applyMatrix4(camera.matrixWorldInverse).z;
      assert.ok(Number.isFinite(depth) && depth < -0.01, "Mesh bounds cross or lie behind the camera");
      p.project(camera);
      const px = x! + (p.x + 1) * width! / 2, py = y! + (1 - p.y) * height! / 2;
      assert.ok(Number.isFinite(px) && Number.isFinite(py), "Mesh bounds did not project");
      b.minX = Math.min(b.minX, px); b.maxX = Math.max(b.maxX, px);
      b.minY = Math.min(b.minY, py); b.maxY = Math.max(b.maxY, py);
    }
  }
  const entries = Object.entries(bounds);
  assert.ok(entries.length >= 2, "Lasso requires two selectable kinds");
  for (const [id, b] of entries) {
    const margin = 6;
    const left = b.minX - margin, top = b.minY - margin;
    const halfWidth = b.maxX - b.minX + 2 * margin, convexHeight = b.maxY - b.minY + 2 * margin;
    const right = left + halfWidth * 2, bottom = top + convexHeight / 0.93;
    if (left <= x! || top <= y! || right >= x! + width! || bottom >= y! + height! || left <= rectX! || top <= rectY! || right >= rectX! + rectWidth! || bottom >= rectY! + rectHeight!) continue;
    if (entries.some(([other, q]) => other !== id && q.minX <= right && q.maxX >= left && q.minY <= bottom && q.maxY >= top)) continue;
    return { ids: [id], bounds, points: fixture.path.map(([u, v]) => ({ x: left + u! * (right - left), y: top + v! * (bottom - top) })) };
  }
  throw new Error("Cannot isolate one kind with the bounded Lasso fixture");
}
