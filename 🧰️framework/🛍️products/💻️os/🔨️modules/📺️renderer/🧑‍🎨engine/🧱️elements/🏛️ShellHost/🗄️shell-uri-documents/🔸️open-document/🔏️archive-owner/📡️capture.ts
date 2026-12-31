/** 🔐️ Correlates a folder capture with its worker-issued permit and exact live owner. */
import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { documentOpeningDeadlineMs } from "@semio-tech/framework/browser-bundle/child/schema";

type Owner = { documentId: string; clientInstanceId: string; spaceId?: string };
type Terminal = Extract<BackboneWorkerResponse, { kind: "folder-capture-terminal" }>["result"];
type Capture = { submit(archive: Uint8Array): Promise<Terminal | null>; cancel(): Promise<boolean> };

/** 📨️ Waits for the exact worker reply while leaving custody with the worker on timeout. */
export async function beginFolderArchiveCaptureV1(worker: Worker, owner: Owner, source: "auto" | "manual", current: () => boolean, signals: readonly AbortSignal[]): Promise<{ kind: "ready"; capture: Capture } | { kind: "busy" | "unavailable" }> {
  const requestId = crypto.randomUUID().replaceAll("-", ""), identity = { ...owner, requestId };
  const live = () => current() && signals.every(signal => !signal.aborted);
  const send = (request: BackboneWorkerRequest) => { const wire = encodeBackboneWorkerRequest(request); worker.postMessage({ wire }, [wire.buffer]); };
  const receive = <T extends BackboneWorkerResponse>(kind: T["kind"], start: () => void, permitId?: string): Promise<T | null> => new Promise(resolve => {
    let timer: ReturnType<typeof setTimeout>;
    const finish = (value: T | null) => { clearTimeout(timer); worker.removeEventListener("message", onMessage); resolve(value); };
    const onMessage = (event: MessageEvent) => {
      let reply: BackboneWorkerResponse;
      try { reply = decodeBackboneWorkerResponse(event.data.wire); } catch { return; }
      if (reply.kind !== kind || !("requestId" in reply) || reply.requestId !== requestId || !("documentId" in reply) || reply.documentId !== owner.documentId || !("clientInstanceId" in reply) || reply.clientInstanceId !== owner.clientInstanceId || !("spaceId" in reply) && owner.spaceId !== undefined || ("spaceId" in reply && reply.spaceId !== owner.spaceId) || (permitId !== undefined && (!("permitId" in reply) || reply.permitId !== permitId))) return;
      finish(reply as T);
    };
    worker.addEventListener("message", onMessage);
    timer = setTimeout(() => finish(null), documentOpeningDeadlineMs());
    try { start(); } catch { finish(null); }
  });
  if (!live()) return { kind: "unavailable" };
  let settled = false, retiring = false, cancelling: Promise<boolean> | undefined;
  let watcher: ReturnType<typeof setInterval> | undefined;
  let lostOwner!: () => void;
  const lost = new Promise<null>(resolve => { lostOwner = () => resolve(null); });
  const stop = () => { if (watcher !== undefined) clearInterval(watcher); for (const signal of signals) signal.removeEventListener("abort", check); };
  const check = () => { if (!settled && (!live() || retiring)) { if (!live()) lostOwner(); void cancel(); } };
  const cancel = (): Promise<boolean> => { if (settled) return Promise.resolve(true); retiring = true; return cancelling ??= (async () => {
    const reply = await receive<Extract<BackboneWorkerResponse, { kind: "folder-capture-cancelled" }>>("folder-capture-cancelled", () => send({ kind: "folder-capture-cancel", ...identity }));
    if (reply?.outcome === "cancelled" || reply?.outcome === "unavailable") { settled = true; stop(); return true; }
    cancelling = undefined;
    return false;
  })(); };
  for (const signal of signals) signal.addEventListener("abort", check, { once: true });
  watcher = setInterval(check, 200);
  const prepared = await Promise.race([receive<Extract<BackboneWorkerResponse, { kind: "folder-capture-prepared" }>>("folder-capture-prepared", () => send({ kind: "folder-capture-prepare", ...identity, source })), lost]);
  if (!prepared) { void cancel(); return { kind: live() ? "busy" : "unavailable" }; }
  if (prepared.outcome !== "ready") { settled = true; stop(); return { kind: prepared.outcome }; }
  if (!live()) { await cancel(); return { kind: "unavailable" }; }
  const permitId = prepared.permitId;
  let submitted = false;
  const capture: Capture = {
    cancel,
    async submit(archive) {
      if (settled || !live()) { if (!settled) await cancel(); return null; }
      if (submitted) return null;
      submitted = true;
      const reply = await receive<Extract<BackboneWorkerResponse, { kind: "folder-capture-terminal" }>>("folder-capture-terminal", () => send({ kind: "folder-capture-submit", ...identity, permitId, archive }), permitId);
      if (reply) { settled = true; stop(); }
      else void cancel();
      return live() ? reply?.result ?? null : null;
    },
  };
  return { kind: "ready", capture };
}
