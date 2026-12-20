/** 📥️ Sends one guest-issued media loan through its exact signed worker actor. */
import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import retryPolicy from "../../../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🔣️retry-policy.json";
import type { OriginalMediaExchange, OriginalMediaRequest } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";

type Reply = Extract<BackboneWorkerResponse, { kind: "signed-original-media-reply" }>;
type Scope = Readonly<{ spaceId: string; documentId: string; clientInstanceId: string }>;
type Publication = Pick<Reply, "mutationCount" | "hostEffects" | "historyPatches">;
type Frame = Extract<BackboneWorkerRequest, { kind: "signed-original-media-open" | "signed-original-media-cancel" | "signed-original-media-cross" }>["frame"];

/** 🪪️ A reply completes only the exact captured worker, request, document and client. */
export function signedOriginalMediaExchange(worker: Worker, scope: Scope, request: OriginalMediaRequest, current: () => boolean, publish: (result: Publication) => Promise<"applied" | "unavailable">): OriginalMediaExchange {
  if (request.loan.instanceId !== 0 || request.loan.documentId !== scope.documentId) throw new Error("signed-original-media.wrong-owner");
  const issued = { ...request, loan: { ...request.loan, instanceId: 0 as const } };
  let opened: Promise<void> | undefined;
  let active = false, closed = false, ambiguous = false, ambiguousTerminal = false;
  let appliedRequest: string | undefined;
  const round = (kind: "signed-original-media-open" | "signed-original-media-cancel" | "signed-original-media-cross" | "signed-original-media-applied", requestId: string, frame?: Frame, signal?: AbortSignal): Promise<Reply> => {
    const message = { kind, ...scope, requestId, issued, ...(frame ? { frame } : {}) } as BackboneWorkerRequest;
    return new Promise((resolve, reject) => {
      const finish = (error?: Error, reply?: Reply) => { clearTimeout(timer); signal?.removeEventListener("abort", aborted); worker.removeEventListener("message", receive); worker.removeEventListener("error", failed); worker.removeEventListener("messageerror", failed); error ? reject(error) : resolve(reply!); };
      const receive = (event: MessageEvent) => {
        let reply: BackboneWorkerResponse; try { reply = event.data && "wire" in event.data ? decodeBackboneWorkerResponse(event.data.wire) : event.data; } catch { return; }
        if (reply.kind !== "signed-original-media-reply" || reply.requestId !== requestId || reply.spaceId !== scope.spaceId || reply.documentId !== scope.documentId || reply.clientInstanceId !== scope.clientInstanceId) return;
        finish(undefined, reply);
      };
      const failed = () => finish(new Error("signed-original-media.worker-unavailable"));
      const aborted = () => finish(signal?.reason instanceof Error ? signal.reason : new Error("signed-original-media.cancelled"));
      const timer = setTimeout(() => finish(new Error("signed-original-media.receipt-timeout")), retryPolicy.receiptMs);
      if (signal?.aborted) { aborted(); return; }
      signal?.addEventListener("abort", aborted, { once: true });
      worker.addEventListener("message", receive); worker.addEventListener("error", failed); worker.addEventListener("messageerror", failed);
      try { worker.postMessage({ wire: encodeBackboneWorkerRequest(message) }); } catch (error) { finish(error instanceof Error ? error : new Error(String(error))); }
    });
  };
  const retry = async (kind: "signed-original-media-cross" | "signed-original-media-applied", id: string, frame: Frame | undefined, signal?: AbortSignal): Promise<Reply> => {
    let error: unknown;
    for (let attempt = 0; attempt < retryPolicy.attempts; attempt++) {
      try { return await round(kind, id, frame, signal); } catch (caught) {
        if (signal?.aborted) throw caught;
        error = caught;
        if (attempt + 1 < retryPolicy.attempts) await new Promise<void>((resolve, reject) => {
          const timer = setTimeout(() => { signal?.removeEventListener("abort", abort); resolve(); }, retryPolicy.delayMs);
          const abort = () => { clearTimeout(timer); reject(signal?.reason instanceof Error ? signal.reason : new Error("signed-original-media.cancelled")); };
          signal?.addEventListener("abort", abort, { once: true });
          if (signal?.aborted) abort();
        });
      }
    }
    throw error;
  };
  const ensureOpen = (signal?: AbortSignal) => opened ??= round("signed-original-media-open", crypto.randomUUID(), undefined, signal).then(reply => { if (reply.status !== "opened") throw new Error("signed-original-media.open-refused"); });
  return {
    current,
    async cross(frame, bytes, owned, signal) {
      if (frame.loan.operationId !== issued.loan.operationId || frame.loan.generation !== issued.loan.generation || frame.loan.instanceId !== 0 || frame.loan.documentId !== issued.loan.documentId || frame.loan.baseRevision !== issued.loan.baseRevision) throw new Error("signed-original-media.changed-loan");
      if (closed) { if (frame.kind === "cancel") return; throw new Error("signed-original-media.closed"); }
      if (active) throw new Error("signed-original-media.concurrent-crossing");
      if (ambiguous && (frame.kind !== "cancel" || ambiguousTerminal)) throw new Error("signed-original-media.application-ambiguous");
      active = true;
      try {
        if (frame.kind !== "cancel" && (!current() || !owned())) throw new Error("signed-original-media.stale-owner");
        if (appliedRequest) {
          if (frame.kind !== "complete" && frame.kind !== "cancel") throw new Error("signed-original-media.application-ambiguous");
          const ack = await retry("signed-original-media-applied", appliedRequest, undefined, signal);
          if (ack.status !== "accepted") throw new Error("signed-original-media.application-ambiguous");
          appliedRequest = undefined; closed = true; return;
        }
        await ensureOpen(signal);
        if (frame.kind === "cancel") { const marked = await round("signed-original-media-cancel", crypto.randomUUID(), undefined, signal); if (marked.status !== "cancel-pending") throw new Error("signed-original-media.cancel-refused"); }
        const crossing = frame.kind === "begin" ? { kind: frame.kind, name: frame.name, mediaType: frame.mediaType, byteLength: frame.byteLength } as const
          : frame.kind === "page" ? { kind: frame.kind, index: frame.index, bytes: Array.from(bytes ?? []) } as const : { kind: frame.kind } as const;
        const id = crypto.randomUUID();
        const terminal = frame.kind === "complete" || frame.kind === "cancel";
        let reply: Reply;
        try {
          reply = terminal ? await retry("signed-original-media-cross", id, crossing, signal) : await round("signed-original-media-cross", id, crossing, signal);
        } catch (error) {
          ambiguous = true; ambiguousTerminal = terminal;
          throw error;
        }
        if (reply.status !== "accepted") throw new Error("signed-original-media.cross-refused");
        if (!current()) { ambiguous = true; ambiguousTerminal = terminal; throw new Error("signed-original-media.stale-owner"); }
        if (ambiguous) {
          if (reply.mutationCount || reply.hostEffects.length || reply.historyPatches.length) throw new Error("signed-original-media.application-ambiguous");
          closed = true; return;
        } else {
          ambiguous = true; ambiguousTerminal = terminal;
          if (await publish(reply) !== "applied") throw new Error("signed-original-media.application-ambiguous");
          ambiguous = false; ambiguousTerminal = false;
        }
        if (terminal) {
          appliedRequest = id;
          const ack = await retry("signed-original-media-applied", id, undefined, signal);
          if (ack.status !== "accepted") throw new Error("signed-original-media.application-ambiguous");
          appliedRequest = undefined; closed = true;
        }
      } finally { active = false; }
    },
  };
}
