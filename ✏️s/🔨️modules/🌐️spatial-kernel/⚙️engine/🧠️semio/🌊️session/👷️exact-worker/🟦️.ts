import { validateExactCutRequest, validateExactSeparationRequest, validateExactPreviewIdentity } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️";
import type { ExactCutProgress, ExactSeparationWorkerRequest, ExactCutWorkerResult, ExactWorkerCommand, ExactWorkerEndpoint, ExactWorkerReply } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🔌️exact-worker/🟦️";

/** 🌊️ The exact worker uses one session authority for its whole pipeline. */
export interface ExactSolidSession {
  ready(): Promise<void>;
  importExactGlb(bytes: Uint8Array): Promise<string>;
  importExactTopology?(bytes: Uint8Array): Promise<string>;
  importExactTopologyWithSource?(topology: Uint8Array, source: Uint8Array): Promise<string>;
  exactPlacement(source: string, affine: Float64Array, options: { signal: AbortSignal; onProgress: (progress: { phase: string; turns: number; completed?: number; total?: number }) => void }): Promise<string>;
  exactSolidsDisjoint?(stock: string, cutter: string, options: { signal: AbortSignal }): Promise<boolean>;
  exactDifference(stock: string, cutter: string, options: { signal: AbortSignal; onProgress: (progress: { phase: string; turns: number; completed?: number; total?: number }) => void }): Promise<string>;
  previewExact(handle: string, tolerance: number, options: { signal: AbortSignal; onProgress: (progress: { phase: string; turns: number; completed?: number; total?: number }) => void }): Promise<ExactCutWorkerResult>;
  close(): Promise<void>;
}

/** 🧰️ Sends one certified outcome after releasing its entire native session. */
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
  const run = async (kind: "run" | "separation", id: number, request: ExactSeparationWorkerRequest, signal: AbortSignal) => {
    let session: ExactSolidSession | undefined, result: ExactCutWorkerResult | undefined, failure: Error | undefined;
    let disjoint: boolean | undefined;
    const fail = (error: unknown, fallback: string) => {
      failure ??= error instanceof Error ? error : new Error(error == null ? fallback : String(error));
    };
    const check = () => { if (signal.aborted) throw cancelled(); };
    const progress = (stage: ExactCutProgress["stage"], cutter?: number) => (detail: { phase: string; turns: number; completed?: number; total?: number }) => {
      send({ kind: "progress", id, progress: { stage, cutter, phase: detail.phase, turns: detail.turns, completed: detail.completed, total: detail.total } });
    };
    try {
      if (kind === "run") validateExactCutRequest(request); else validateExactSeparationRequest(request);
      check();
      const owner = session = factory();
      const admit = (bytes: Uint8Array, format?: "topology", source?: Uint8Array) => {
        if (source !== undefined) {
          if (format !== "topology" || !owner.importExactTopologyWithSource) throw new Error("geometry.exact-paired-binding-required");
          return owner.importExactTopologyWithSource(bytes, source);
        }
        if (format !== "topology") return owner.importExactGlb(bytes);
        if (!owner.importExactTopology) throw new Error("geometry.exact-topology-binding-required");
        return owner.importExactTopology(bytes);
      };
      send({ kind: "progress", id, progress: { stage: "initialize" } });
      await session.ready();
      send({ kind: "ready", id }); check();
      send({ kind: "progress", id, progress: { stage: "import" } });
      let stock = await admit(request.stock, request.stockFormat, request.stockSource); check();
      for (let index = 0; index < request.cutters.length; index++) {
        const cutter = request.cutters[index];
        send({ kind: "progress", id, progress: { stage: "import", cutter: index } });
        const source = await admit(cutter.bytes, cutter.format, cutter.source); check();
        const placed = await session.exactPlacement(source, cutter.relativeTransform, { signal, onProgress: progress("placement", index) }); check();
        if (kind === "separation") {
          send({ kind: "progress", id, progress: { stage: "separation", cutter: index } });
          disjoint = await session.exactSolidsDisjoint?.(stock, placed, { signal }) === true;
          check();
          if (!disjoint) break;
        } else {
          stock = await session.exactDifference(stock, placed, { signal, onProgress: progress("difference", index) }); check();
        }
      }
      if (kind === "run") { result = await session.previewExact(stock, request.tolerance, { signal, onProgress: progress("preview") }); check(); }
    } catch (error) { fail(error, "geometry.exact-worker-run"); }
    if (session) {
      try { send({ kind: "progress", id, progress: { stage: "retire" } }); }
      catch (error) { fail(error, "geometry.exact-worker-transport"); }
      try { await session.close(); }
      catch (error) { fail(error, "geometry.exact-worker-retirement"); }
    }
    if (signal.aborted) failure ??= cancelled();
    if (!failure && kind === "separation" && disjoint !== undefined) { send({ kind: "separation", id, disjoint }); return; }
    if (failure || !result) { send({ kind: "error", id, error: failure?.message ?? "geometry.exact-worker-result" }); return; }
    try {
      const { positions, normals, indices, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, vertexIds, certificate, labels, edgeSources, edgeFeatures, sphereRim } = result;
      if (!(positions instanceof Float32Array) || !(normals instanceof Float32Array) || !(indices instanceof Uint32Array) || !(faceIds instanceof Uint32Array) || !(triangleSources instanceof Uint8Array) || !(edgePositions instanceof Float32Array) || !(edgeIds instanceof Uint32Array) || !(edgeSeams instanceof Uint8Array) || !(vertexIds instanceof Uint32Array) || positions.length % 3 || normals.length !== positions.length || indices.length % 3 || faceIds.length !== indices.length / 3 || triangleSources.length !== faceIds.length || vertexIds.length !== positions.length / 3 || edgePositions.length % 6 || edgeIds.length !== edgePositions.length / 6 || edgeSeams.length !== edgeIds.length) throw new Error("geometry.exact-worker-result");
      validateExactPreviewIdentity(result, request.cutters.length);
      const arrays = [positions, normals, indices, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, vertexIds];
      if (edgeSources && edgeFeatures) arrays.push(edgeSources, edgeFeatures);
      if (arrays.some(array => !(array.buffer instanceof ArrayBuffer))) throw new Error("geometry.exact-worker-result-buffer");
      const transfer = [...new Set(arrays.map(array => array.buffer))] as Transferable[];
      send({ kind: "result", id, result: { positions, normals, indices, faceIds, triangleSources, edgePositions, edgeIds, edgeSeams, vertexIds, certificate, labels, ...(edgeSources && edgeFeatures ? { edgeSources, edgeFeatures } : {}), ...(sphereRim ? { sphereRim } : {}) } }, transfer);
    } catch (error) { send({ kind: "error", id, error: error instanceof Error ? error.message : String(error) }); }
  };
  const listener = (event: MessageEvent) => {
    const message = event.data as ExactWorkerCommand;
    if (message?.kind === "close") { closing = true; active?.cancel.abort(); finishClose(); return; }
    if (message?.kind === "cancel") { if (active?.id === message.id) active.cancel.abort(); return; }
    if ((message?.kind !== "run" && message?.kind !== "separation") || !Number.isSafeInteger(message.id) || message.id < 1) return;
    if (closing || active) { send({ kind: "error", id: message.id, error: closing ? "geometry.exact-worker-closed" : "geometry.exact-worker-active" }); return; }
    const cancel = new AbortController(); active = { id: message.id, cancel };
    void run(message.kind, message.id, message.request, cancel.signal).finally(() => { active = undefined; finishClose(); });
  };
  scope.addEventListener("message", listener); scope.start?.();
}
