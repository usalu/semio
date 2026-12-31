import { validateExactCutRequest } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️";
import type { ExactCutProgress, ExactCutWorkerRequest, ExactCutWorkerResult, ExactWorkerCommand, ExactWorkerEndpoint, ExactWorkerReply } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️";

/** 🌊️ The exact worker uses one session authority for its whole pipeline. */
export interface ExactSolidSession {
  importExactGlb(bytes: Uint8Array): Promise<string>;
  exactPlacement(source: string, affine: Float64Array, options: { signal: AbortSignal; onProgress: (progress: { phase: string; turns: number; completed?: number; total?: number }) => void }): Promise<string>;
  exactDifference(stock: string, cutter: string, options: { signal: AbortSignal; onProgress: (progress: { phase: string; turns: number; completed?: number; total?: number }) => void }): Promise<string>;
  previewExact(handle: string, tolerance: number, options: { signal: AbortSignal; onProgress: (progress: { phase: string; turns: number; completed?: number; total?: number }) => void }): Promise<ExactCutWorkerResult>;
  close(): Promise<void>;
}

/** 🧰️ Sends one completed preview after releasing its entire native session. */
export function serveExactSolidWorker(scope: ExactWorkerEndpoint, factory: () => ExactSolidSession): void {
  let active: { id: number; cancel: AbortController } | undefined;
  let closing = false, closed = false;
  const send = (reply: ExactWorkerReply, transfer: Transferable[] = []) => scope.postMessage(reply, transfer);
  const cancelled = () => new Error("geometry.exact-solid-cancelled");
  const finishClose = () => {
    if (closing && !active && !closed) {
      closed = true; send({ kind: "closed" });
      scope.removeEventListener("message", listener); scope.close?.();
    }
  };
  const run = async (id: number, request: ExactCutWorkerRequest, signal: AbortSignal) => {
    let session: ExactSolidSession | undefined, result: ExactCutWorkerResult | undefined, failure: unknown;
    const check = () => { if (signal.aborted) throw cancelled(); };
    const progress = (stage: ExactCutProgress["stage"], cutter?: number) => (detail: { phase: string; turns: number; completed?: number; total?: number }) => {
      send({ kind: "progress", id, progress: { stage, cutter, phase: detail.phase, turns: detail.turns, completed: detail.completed, total: detail.total } });
    };
    try {
      validateExactCutRequest(request); check();
      session = factory();
      send({ kind: "progress", id, progress: { stage: "import" } });
      let stock = await session.importExactGlb(request.stock); check();
      for (let index = 0; index < request.cutters.length; index++) {
        const cutter = request.cutters[index];
        send({ kind: "progress", id, progress: { stage: "import", cutter: index } });
        const source = await session.importExactGlb(cutter.bytes); check();
        const placed = await session.exactPlacement(source, cutter.relativeTransform, { signal, onProgress: progress("placement", index) }); check();
        stock = await session.exactDifference(stock, placed, { signal, onProgress: progress("difference", index) }); check();
      }
      result = await session.previewExact(stock, request.tolerance, { signal, onProgress: progress("preview") }); check();
    } catch (error) { failure = error; }
    if (session) {
      try { send({ kind: "progress", id, progress: { stage: "retire" } }); await session.close(); }
      catch (error) { failure ??= error; }
    }
    if (signal.aborted) failure ??= cancelled();
    if (failure || !result) { send({ kind: "error", id, error: failure instanceof Error ? failure.message : String(failure ?? "geometry.exact-worker-result") }); return; }
    try {
      const { positions, normals, indices, faceIds, triangleRoles, edgePositions, edgeIds, edgeSeams, vertexIds, labels } = result;
      if (!(positions instanceof Float32Array) || !(normals instanceof Float32Array) || !(indices instanceof Uint32Array) || !(faceIds instanceof Uint32Array) || !(triangleRoles instanceof Uint8Array) || !(edgePositions instanceof Float32Array) || !(edgeIds instanceof Uint32Array) || !(edgeSeams instanceof Uint8Array) || !(vertexIds instanceof Uint32Array) || positions.length % 3 || normals.length !== positions.length || indices.length % 3 || faceIds.length !== indices.length / 3 || triangleRoles.length !== faceIds.length || vertexIds.length !== positions.length / 3 || edgePositions.length % 6 || edgeIds.length !== edgePositions.length / 6 || edgeSeams.length !== edgeIds.length) throw new Error("geometry.exact-worker-result");
      const arrays = [positions, normals, indices, faceIds, triangleRoles, edgePositions, edgeIds, edgeSeams, vertexIds];
      if (arrays.some(array => !(array.buffer instanceof ArrayBuffer))) throw new Error("geometry.exact-worker-result-buffer");
      const transfer = [...new Set(arrays.map(array => array.buffer))] as Transferable[];
      send({ kind: "result", id, result: { positions, normals, indices, faceIds, triangleRoles, edgePositions, edgeIds, edgeSeams, vertexIds, labels: labels && { faces: labels.faces, edges: labels.edges } } }, transfer);
    } catch (error) { send({ kind: "error", id, error: error instanceof Error ? error.message : String(error) }); }
  };
  const listener = (event: MessageEvent) => {
    const message = event.data as ExactWorkerCommand;
    if (message?.kind === "close") { closing = true; active?.cancel.abort(); finishClose(); return; }
    if (message?.kind === "cancel") { if (active?.id === message.id) active.cancel.abort(); return; }
    if (message?.kind !== "run" || !Number.isSafeInteger(message.id)) return;
    if (closing || active) { send({ kind: "error", id: message.id, error: closing ? "geometry.exact-worker-closed" : "geometry.exact-worker-active" }); return; }
    const cancel = new AbortController(); active = { id: message.id, cancel };
    void run(message.id, message.request, cancel.signal).finally(() => { active = undefined; finishClose(); });
  };
  scope.addEventListener("message", listener); scope.start?.();
}
