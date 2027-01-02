import assert from "node:assert/strict";
import { Mesh, MeshBasicMaterial, PlaneGeometry, Raycaster, Vector3 } from "three";
import { prepareWorldSurfaceSnapshotV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/👷️preparation/📏️snapshot.ts";

const mesh = new Mesh(new PlaneGeometry(4, 4, 240, 240), new MeshBasicMaterial());
const standardSampler = Mesh.prototype.getVertexPosition;
const ray = new Raycaster(new Vector3(0.117, 0.329, 5), new Vector3(0, 0, -1));
const direct = ray.intersectObject(mesh)[0];
assert.ok(direct);

async function sample(packed: boolean) {
  mesh.getVertexPosition = packed ? standardSampler : function (index, target) {
    return standardSampler.call(this, index, target);
  };
  let submittedAt = 0;
  const startedAt = performance.now();
  const result = await prepareWorldSurfaceSnapshotV1(mesh, {
    signal: AbortSignal.timeout(8_000), chunk: 4096, maximumBytes: 64 * 1024 * 1024,
    poseRevision: () => 0, consumerRevision: () => 0, yieldStep: async () => {},
    onWorkerStart: () => { submittedAt = performance.now(); },
  });
  try {
    assert.ok(submittedAt);
    const hits: ReturnType<Raycaster["intersectObject"]> = [];
    result.raycast(mesh, ray, hits);
    assert.equal(hits[0]?.faceIndex, direct!.faceIndex);
    assert.equal(hits[0]?.distance, direct!.distance);
    return submittedAt - startedAt;
  } finally {
    result.dispose();
  }
}

try {
  await sample(false);
  await sample(true);
  const timings = { packed: [] as number[], generic: [] as number[] };
  for (const packed of [false, true, true, false, false, true]) {
    const ms = await sample(packed);
    timings[packed ? "packed" : "generic"].push(Math.round(ms * 100) / 100);
  }
  console.log(JSON.stringify({ triangles: 115200, timings }));
} finally {
  mesh.geometry.dispose();
  mesh.material.dispose();
}
