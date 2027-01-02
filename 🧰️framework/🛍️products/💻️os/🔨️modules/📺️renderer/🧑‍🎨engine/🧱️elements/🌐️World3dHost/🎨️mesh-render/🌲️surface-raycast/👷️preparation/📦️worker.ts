import { Mesh, MeshBVH, type BufferGeometry } from "@semio-tech/ui-react";
import { worldLocalRay } from "../📏️local-ray.ts";
import type { SurfaceReplyV1, SurfaceRequestV1 } from "./🔣️wire.ts";

type SurfaceMesh = InstanceType<typeof Mesh>;
type Raycast = SurfaceMesh["raycast"];
export type PreparedWorkerV1 = { readonly bytes: number; raycast(mesh: SurfaceMesh, raycaster: Parameters<Raycast>[0], intersections: Parameters<Raycast>[1]): void; dispose(): void };

/** 🧵️ Builds on a module worker using only transferred owned copies. */
export function prepareWorldSurfaceWorkerV1(geometry: BufferGeometry, positions: Float32Array, indices: Uint32Array, signal: AbortSignal, maximumResultBytes: number, onStart?: () => void): Promise<PreparedWorkerV1> {
  signal.throwIfAborted();
  const groups = geometry.groups.map(group => [group.start, group.count, group.materialIndex]);
  const range = [geometry.drawRange.start, geometry.drawRange.count];
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL("./🧵️surface-pick-worker.ts", import.meta.url), { type: "module" });
    let settled = false;
    const finish = (error?: unknown, data?: Extract<SurfaceReplyV1, { ok: true }>["data"]) => {
      if (settled) return;
      settled = true; signal.removeEventListener("abort", abort); worker.terminate();
      if (error || !data) { reject(error ?? new Error("surface worker failed")); return; }
      try {
        const bytes = data.roots.reduce((sum, root) => sum + root.byteLength, 0) + (data.indirectBuffer?.byteLength ?? 0);
        if (!Number.isSafeInteger(bytes) || bytes > maximumResultBytes) throw new Error("surface result budget");
        let tree: MeshBVH | null = MeshBVH.deserialize(data as Parameters<typeof MeshBVH.deserialize>[0], geometry, { setIndex: false });
        resolve({ bytes, dispose() { tree = null; }, raycast(mesh, raycaster, intersections) {
          if (!tree) return;
          const local = worldLocalRay(mesh, raycaster); if (!local) return;
          const hit = tree.raycastFirst(local.ray, mesh.material, local.near, local.far); if (!hit) return;
          const point = hit.point.clone().applyMatrix4(mesh.matrixWorld);
          const distance = raycaster.ray.origin.distanceTo(point);
          if (distance < raycaster.near || distance > raycaster.far) return;
          intersections.push({ ...hit, point, distance, object: mesh } as Parameters<Raycast>[1][number]);
        } });
      } catch (failure) { reject(failure); }
    };
    const abort = () => finish(signal.reason ?? new DOMException("Cancelled", "AbortError"));
    signal.addEventListener("abort", abort, { once: true });
    worker.onmessage = event => { const reply = event.data as SurfaceReplyV1; if (reply?.ok === true) finish(undefined, reply.data); else finish(new Error(reply?.ok === false ? reply.error : "surface worker failed")); };
    worker.onerror = event => finish(new Error(event.message));
    try { onStart?.(); worker.postMessage({ positions, indices, groups, range, maximumResultBytes } satisfies SurfaceRequestV1, [positions.buffer, indices.buffer]); }
    catch (error) { finish(error); }
  });
}
