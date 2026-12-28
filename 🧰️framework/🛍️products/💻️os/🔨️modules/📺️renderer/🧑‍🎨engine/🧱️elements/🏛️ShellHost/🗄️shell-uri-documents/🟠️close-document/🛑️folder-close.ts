import { decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, type BackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";

type CloseRequest = Extract<BackboneWorkerRequest, {kind: "prepareClose" | "cancelClose" | "commitClose"}>;
type CloseAddress = Omit<CloseRequest, "kind">;

/** 🛑️ Prepares and commits a folder close under the same worker identity and request. */
export function closeVerifiedFolderV1(worker: Worker, address: CloseAddress, current: () => boolean, signal: AbortSignal, timeoutMs: number): Promise<"closed" | "unsaved" | "cancelled"> {
  return new Promise(resolve => {
    let phase: "prepare" | "commit" | "done" = "prepare";
    let timer: ReturnType<typeof setTimeout>;
    const send = (kind: CloseRequest["kind"]) => worker.postMessage({ wire: encodeBackboneWorkerRequest({ kind, ...address }) });
    const finish = (outcome: "closed" | "unsaved" | "cancelled"): void => {
      if (phase === "done") return;
      phase = "done";
      clearTimeout(timer);
      worker.removeEventListener("message", receive);
      worker.removeEventListener("error", failed);
      worker.removeEventListener("messageerror", failed);
      signal.removeEventListener("abort", cancel);
      if (outcome !== "closed") try {send("cancelClose");} catch {}
      resolve(outcome);
    };
    const failed = () => finish("unsaved");
    const cancel = () => {
      if (phase === "prepare") finish("cancelled");
      else if (phase === "commit") try {send("cancelClose");} catch {failed();}
    };
    const receive = (event: MessageEvent): void => {
      let reply: BackboneWorkerResponse;
      try {reply = event.data && "wire" in event.data ? decodeBackboneWorkerResponse(event.data.wire) : event.data;} catch {return;}
      if (reply?.kind !== "closeReceipt" || reply.requestId !== address.requestId || reply.documentId !== address.documentId
        || reply.clientInstanceId !== address.clientInstanceId || reply.spaceId !== address.spaceId) return;
      if (reply.status === "ready" && phase === "prepare") {
        if (signal.aborted || !current()) return finish("cancelled");
        phase = "commit";
        clearTimeout(timer);
        timer = setTimeout(failed, timeoutMs);
        try {send("commitClose");} catch {failed();}
      } else if (reply.status === "closed" && phase === "commit") finish("closed");
      else if (reply.status === "cancelled") finish("cancelled");
      else if (reply.status === "unsaved" || reply.status === "stale") failed();
    };
    if (signal.aborted || !current()) return resolve("cancelled");
    worker.addEventListener("message", receive);
    worker.addEventListener("error", failed);
    worker.addEventListener("messageerror", failed);
    signal.addEventListener("abort", cancel, { once: true });
    timer = setTimeout(failed, timeoutMs);
    try {send("prepareClose");} catch {failed();}
  });
}
