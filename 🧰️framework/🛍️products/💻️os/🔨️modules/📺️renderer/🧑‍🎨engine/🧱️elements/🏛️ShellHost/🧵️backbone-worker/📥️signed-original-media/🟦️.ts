/** 📥️ Sends one guest-issued media loan through its exact signed worker actor. */
import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import type { OriginalMediaExchange, OriginalMediaRequest } from "../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";

type Reply = Extract<BackboneWorkerResponse, { kind: "signed-original-media-reply" }>;
type Scope = Readonly<{ spaceId: string; documentId: string; clientInstanceId: string }>;
type Publication = Pick<Reply, "mutationCount" | "hostEffects" | "historyPatches">;

/** 🪪️ A reply completes only the exact captured worker, request, document and client. */
export function signedOriginalMediaExchange(worker: Worker, scope: Scope, request: OriginalMediaRequest, current: () => boolean, publish: (result: Publication) => Promise<void>): OriginalMediaExchange {
  if (request.loan.instanceId !== 0 || request.loan.documentId !== scope.documentId) throw new Error("signed-original-media.wrong-owner");
  const issued = { ...request, loan: { ...request.loan, instanceId: 0 as const } };
  let opened: Promise<void> | undefined; let active = false; let closed = false;
  const round = (kind: "signed-original-media-open" | "signed-original-media-cancel" | "signed-original-media-cross", frame?: Extract<BackboneWorkerRequest, { kind: "signed-original-media-open" | "signed-original-media-cancel" | "signed-original-media-cross" }>["frame"]): Promise<Reply> => {
    const requestId = crypto.randomUUID();
    const message = { kind, ...scope, requestId, issued, ...(frame ? { frame } : {}) } as BackboneWorkerRequest;
    return new Promise((resolve, reject) => {
      const finish = (error?: Error, reply?: Reply) => { clearTimeout(timer); worker.removeEventListener("message", receive); worker.removeEventListener("error", failed); worker.removeEventListener("messageerror", failed); error ? reject(error) : resolve(reply!); };
      const receive = (event: MessageEvent) => {
        let reply: BackboneWorkerResponse; try { reply = event.data && "wire" in event.data ? decodeBackboneWorkerResponse(event.data.wire) : event.data; } catch { return; }
        if (reply.kind !== "signed-original-media-reply" || reply.requestId !== requestId || reply.spaceId !== scope.spaceId || reply.documentId !== scope.documentId || reply.clientInstanceId !== scope.clientInstanceId) return;
        finish(undefined, reply);
      };
      const failed = () => finish(new Error("signed-original-media.worker-unavailable"));
      const timer = setTimeout(() => finish(new Error("signed-original-media.receipt-timeout")), 300_000);
      worker.addEventListener("message", receive); worker.addEventListener("error", failed); worker.addEventListener("messageerror", failed);
      try { worker.postMessage({ wire: encodeBackboneWorkerRequest(message) }); } catch (error) { finish(error instanceof Error ? error : new Error(String(error))); }
    });
  };
  const ensureOpen = () => opened ??= round("signed-original-media-open").then(reply => { if (reply.status !== "opened") throw new Error("signed-original-media.open-refused"); });
  return {
    current,
    async cross(frame, bytes, owned) {
      if (closed) { if (frame.kind === "cancel") return; throw new Error("signed-original-media.closed"); }
      if (active) throw new Error("signed-original-media.concurrent-crossing");
      if (frame.loan.operationId !== issued.loan.operationId || frame.loan.generation !== issued.loan.generation || frame.loan.instanceId !== 0 || frame.loan.documentId !== issued.loan.documentId || frame.loan.baseRevision !== issued.loan.baseRevision) throw new Error("signed-original-media.changed-loan");
      active = true;
      try {
        if (frame.kind !== "cancel" && (!current() || !owned())) throw new Error("signed-original-media.stale-owner");
        await ensureOpen();
        if (frame.kind === "cancel") { const marked = await round("signed-original-media-cancel"); if (marked.status !== "cancel-pending") throw new Error("signed-original-media.cancel-refused"); }
        const crossing = frame.kind === "begin" ? { kind: frame.kind, name: frame.name, mediaType: frame.mediaType, byteLength: frame.byteLength } as const
          : frame.kind === "page" ? { kind: frame.kind, index: frame.index, bytes: Array.from(bytes ?? []) } as const : { kind: frame.kind } as const;
        const reply = await round("signed-original-media-cross", crossing);
        if (reply.status !== "accepted") throw new Error("signed-original-media.cross-refused");
        if (!current()) throw new Error("signed-original-media.stale-owner");
        await publish(reply);
        if (frame.kind === "complete" || frame.kind === "cancel") closed = true;
      } finally { active = false; }
    },
  };
}
