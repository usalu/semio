import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { BufferAttribute, BufferGeometry, BackSide, FrontSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import { MeshBVH } from "three-mesh-bvh";
import fixture from "./surface-bvh-proof.json" with { type: "json" };

const packed = new URL("./🗑️generated/surface-worker-bundle/", import.meta.url);
const bundle = await readFile(new URL("surface-preparation.js", packed), "utf8");
const workerPath = bundle.match(/new URL\("(assets\/[^"]+\.js)", import\.meta\.url\)/)?.[1];
assert.ok(workerPath, "The preparation bundle did not point to a relative worker asset");
assert.match(decodeURIComponent(workerPath), /^assets\/🧵️surface-pick-worker-[\w-]+\.js$/);

for (const groups of [[], fixture.groups]) {
  const positions = new Float32Array(fixture.positions);
  const indices = new Uint32Array(fixture.indices);
  const geometry = new BufferGeometry()
    .setAttribute("position", new BufferAttribute(positions.slice(), 3))
    .setAttribute("uv", new BufferAttribute(new Float32Array(fixture.uv), 2))
    .setIndex(new BufferAttribute(indices.slice(), 1));
  for (const [start, count, material] of groups) geometry.addGroup(start!, count!, material);
  geometry.setDrawRange(fixture.range[0]!, fixture.range[1]!);
  const material = groups.length
    ? [new MeshBasicMaterial({ side: BackSide }), new MeshBasicMaterial({ side: FrontSide })]
    : new MeshBasicMaterial({ side: FrontSide });
  const mesh = new Mesh(geometry, material);
  const worker = new Worker(new URL(workerPath, packed), { type: "module" });
  try {
    const reply = new Promise<{ ok: boolean; data: Parameters<typeof MeshBVH.deserialize>[0] }>((resolve, reject) => {
      const timeout = setTimeout(() => reject(new Error("Packaged worker did not answer")), 5_000);
      worker.onmessage = event => { clearTimeout(timeout); resolve(event.data); };
      worker.onerror = event => { clearTimeout(timeout); reject(new Error(event.message)); };
    });
    worker.postMessage({ positions, indices, groups, range: fixture.range, maximumResultBytes: 65_536 }, [positions.buffer, indices.buffer]);
    assert.equal(positions.byteLength + indices.byteLength, 0);
    const result = await reply;
    assert.equal(result.ok, true, JSON.stringify(result));
    const hierarchy = MeshBVH.deserialize(result.data, geometry, { setIndex: false });
    for (const [x, y, z, dx, dy, dz, near, far] of fixture.rays) {
      const ray = new Raycaster(new Vector3(x, y, z), new Vector3(dx, dy, dz), near, far);
      const direct = ray.intersectObject(mesh)[0];
      const accelerated = hierarchy.raycastFirst(ray.ray, material, ray.near, ray.far);
      assert.equal(accelerated?.faceIndex, direct?.faceIndex);
      assert.equal(accelerated?.distance, direct?.distance);
      assert.deepEqual(accelerated?.uv?.toArray(), direct?.uv?.toArray());
    }
  } finally {
    worker.terminate();
    for (const entry of Array.isArray(material) ? material : [material]) entry.dispose();
    geometry.dispose();
  }
}
console.log(JSON.stringify({ workerPath, groups: [0, fixture.groups.length], rays: fixture.rays.length * 2 }));
