import type { SurfaceBvhReply, SurfaceBvhRequest } from "./surface-bvh-wire.ts";
import { BufferAttribute, BufferGeometry } from "three";
import { MeshBVH } from "three-mesh-bvh";

self.onmessage = event => {
  try {
    const { positions, indices, groups, range, maximumResultBytes } = event.data as SurfaceBvhRequest;
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(positions, 3));
    geometry.setIndex(new BufferAttribute(indices, 1));
    for (const [start, count, material] of groups) geometry.addGroup(start!, count!, material);
    geometry.setDrawRange(range[0]!, range[1]!);
    const tree = new MeshBVH(geometry, { indirect: true });
    const serialized = MeshBVH.serialize(tree, { cloneBuffers: false }) as ReturnType<typeof MeshBVH.serialize> & { version: number };
    const data = { version: serialized.version, roots: serialized.roots, index: null, indirectBuffer: serialized.indirectBuffer };
    const resultBytes = data.roots.reduce((sum, root) => sum + root.byteLength, 0) + (data.indirectBuffer?.byteLength ?? 0);
    if (!Number.isSafeInteger(maximumResultBytes) || maximumResultBytes < 0 || !Number.isSafeInteger(resultBytes) || resultBytes > maximumResultBytes) throw new Error("worker result budget");
    const transfer = [...data.roots, ...(data.indirectBuffer ? [data.indirectBuffer.buffer] : [])];
    self.postMessage({ ok: true, data } satisfies SurfaceBvhReply, transfer);
  } catch (error) {
    self.postMessage({ ok: false, error: String(error) } satisfies SurfaceBvhReply);
  }
};
