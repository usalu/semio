import { BufferAttribute, BufferGeometry } from "three";
import { MeshBVH } from "three-mesh-bvh";
import type { SurfaceReplyV1, SurfaceRequestV1 } from "./🔣️wire.ts";

const worker = globalThis as unknown as { onmessage: ((event: MessageEvent<SurfaceRequestV1>) => void) | null; postMessage(value: SurfaceReplyV1, transfer: Transferable[]): void };
worker.onmessage = event => {
  try {
    const { positions, indices, groups, range, maximumResultBytes } = event.data;
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new BufferAttribute(positions, 3));
    geometry.setIndex(new BufferAttribute(indices, 1));
    for (const [start, count, material] of groups) geometry.addGroup(start!, count!, material);
    geometry.setDrawRange(range[0]!, range[1]!);
    const tree = new MeshBVH(geometry, { indirect: true });
    const serialized = MeshBVH.serialize(tree, { cloneBuffers: false }) as ReturnType<typeof MeshBVH.serialize> & { version: number };
    const data = { version: serialized.version, roots: serialized.roots, index: null, indirectBuffer: serialized.indirectBuffer };
    const bytes = data.roots.reduce((sum, root) => sum + root.byteLength, 0) + (data.indirectBuffer?.byteLength ?? 0);
    if (!Number.isSafeInteger(maximumResultBytes) || maximumResultBytes < 0 || !Number.isSafeInteger(bytes) || bytes > maximumResultBytes) throw new Error("surface result budget");
    worker.postMessage({ ok: true, data }, [...data.roots, ...(data.indirectBuffer ? [data.indirectBuffer.buffer as ArrayBuffer] : [])]);
  } catch (error) { worker.postMessage({ ok: false, error: String(error) }, []); }
};
