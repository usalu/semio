import type { SurfaceBvhReply, SurfaceBvhRequest } from "./surface-bvh-wire.ts";
import { MeshBVH } from "three-mesh-bvh";
import { MeshBasicMaterial, Ray, Vector3, type BufferGeometry, type Side } from "three";

type SourceAttribute = { readonly array: ArrayLike<number>; readonly itemSize: number; readonly version?: number };
type SurfaceGeometry = { getAttribute(name: string): SourceAttribute | undefined; getIndex(): SourceAttribute | null; readonly groups: readonly { start: number; count: number; materialIndex?: number }[]; readonly drawRange: { start: number; count: number } };
export type SurfaceIndexQuery = { origin: readonly [number, number, number]; direction: readonly [number, number, number]; sides: number | readonly number[]; near: number; far: number };
export type SurfaceIndexHit = { distance: number; point: readonly [number, number, number]; faceIndex: number | null | undefined; face: { a: number; b: number; c: number; materialIndex: number; normal: readonly [number, number, number] } | null; barycoord: readonly [number, number, number] | null; uv: readonly [number, number] | null; uv1: readonly [number, number] | null; normal: readonly [number, number, number] | null } | null;
export type PreparedSurfaceIndex = { readonly workerBytes: number; cast(query: SurfaceIndexQuery): SurfaceIndexHit; dispose(): void };

/** 🧪️ Ticket-only worker prototype: copies inputs, fences the owner and retires the worker. */
export function prepareSurfaceBvh(geometry: SurfaceGeometry, signal: AbortSignal, workerFactory = () => new Worker(new URL("./surface-bvh-proof.worker.ts", import.meta.url), { type: "module" }), owned?: { positions: Float32Array; indices: Uint16Array | Uint32Array }, maximumResultBytes = 64 * 1024 * 1024): Promise<PreparedSurfaceIndex> {
  if (signal.aborted) return Promise.reject(new DOMException("Cancelled", "AbortError"));
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  if (!position || position.itemSize !== 3 || !(position.array instanceof Float32Array) || !index || !(index.array instanceof Uint16Array || index.array instanceof Uint32Array)) return Promise.reject(new Error("unsupported geometry"));
  const positions = owned?.positions ?? position.array.slice(), indices = owned?.indices ?? index.array.slice();
  if (positions.buffer === position.array.buffer || indices.buffer === index.array.buffer || positions.length !== position.array.length || indices.length !== index.array.length) return Promise.reject(new Error("invalid owned copies"));
  const groups = geometry.groups.map(group => [group.start, group.count, group.materialIndex]);
  const range = [geometry.drawRange.start, geometry.drawRange.count];
  const signature = JSON.stringify([groups, range]);
  const positionVersion = position.version, indexVersion = index.version;
  const positionArray = position.array, indexArray = index.array;
  return new Promise((resolve, reject) => {
    const worker = workerFactory();
    let settled = false;
    const finish = (error?: unknown, data?: unknown) => {
      if (settled) return;
      settled = true;
      signal.removeEventListener("abort", abort);
      worker.terminate();
      if (error) reject(error);
      else {
        try {
          if (geometry.getAttribute("position") !== position || geometry.getIndex() !== index || position.array !== positionArray || index.array !== indexArray || position.version !== positionVersion || index.version !== indexVersion || JSON.stringify([geometry.groups.map(group => [group.start, group.count, group.materialIndex]), [geometry.drawRange.start, geometry.drawRange.count]]) !== signature) throw new Error("stale geometry");
          const reply = data as Extract<SurfaceBvhReply, { ok: true }>["data"];
          const workerBytes = reply.roots.reduce((sum, root) => sum + root.byteLength, 0) + (reply.indirectBuffer?.byteLength ?? 0);
          if (!Number.isSafeInteger(workerBytes) || workerBytes > maximumResultBytes) throw new Error("worker result budget");
          let tree: MeshBVH | null = MeshBVH.deserialize(data as Parameters<typeof MeshBVH.deserialize>[0], geometry as BufferGeometry, { setIndex: false });
          resolve({ workerBytes, dispose() { tree = null; }, cast(query) {
            if (!tree) throw new Error("retired index");
            const ray = new Ray(new Vector3(...query.origin), new Vector3(...query.direction));
            const materials = typeof query.sides === "number" ? null : query.sides.map(side => new MeshBasicMaterial({ side: side as Side }));
            let hit;
            try { hit = tree.raycastFirst(ray, materials ?? query.sides as Side, query.near, query.far); }
            finally { materials?.forEach(material => material.dispose()); }
            return hit ? { distance: hit.distance, point: [hit.point.x, hit.point.y, hit.point.z], faceIndex: hit.faceIndex, face: hit.face ? { a: hit.face.a, b: hit.face.b, c: hit.face.c, materialIndex: hit.face.materialIndex, normal: [hit.face.normal.x, hit.face.normal.y, hit.face.normal.z] } : null, barycoord: hit.barycoord ? [hit.barycoord.x, hit.barycoord.y, hit.barycoord.z] : null, uv: hit.uv ? [hit.uv.x, hit.uv.y] : null, uv1: hit.uv1 ? [hit.uv1.x, hit.uv1.y] : null, normal: hit.normal ? [hit.normal.x, hit.normal.y, hit.normal.z] : null } : null;
          } });
        } catch (failure) { reject(failure); }
      }
    };
    const abort = () => finish(new DOMException("Cancelled", "AbortError"));
    signal.addEventListener("abort", abort, { once: true });
    worker.onmessage = event => { const reply = event.data as SurfaceBvhReply; if (reply?.ok === true) finish(undefined, reply.data); else finish(new Error(reply?.ok === false ? reply.error : "worker failed")); };
    worker.onerror = event => finish(new Error(event.message));
    try { worker.postMessage({ positions, indices, groups, range, maximumResultBytes } satisfies SurfaceBvhRequest, [positions.buffer, indices.buffer]); }
    catch (error) { finish(error); }
  });
}
