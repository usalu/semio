/** 🧪️ Instruments only the browser response containing the archive driver or attributed effect; unknown builds fail closed. */
export function instrumentArchiveGate(source: string): { source: string; kind: "driver" | "effect" } | undefined {
  const progress = "progress?.(answer.status);";
  const terminal = /if \(step\.outcome\.kind === "ready"\)\s+return \{ completed \};/gu;
  const origin = "const origin = effect.operationOrigin;";
  const once = (needle: string) => source.split(needle).length === 2;
  if (source.includes("class ArchiveTransfer") && source.includes("documentArchiveLoadReplyV1")) {
    if (!once(progress) || [...source.matchAll(terminal)].length !== 1) throw new Error("archive driver instrumentation seam changed");
    return { kind: "driver", source: source.replace(progress, `${progress} await globalThis.__journeyArchiveGate?.pause(answer.status, signal, host.operation);`).replace(terminal, match => `globalThis.__journeyArchiveGate?.terminal(step.outcome.kind, host.operation); ${match}`) };
  }
  if (source.includes("applyLoadDocumentEffect") && source.includes("hostDocumentCancellationSignal")) {
    if (!once(origin)) throw new Error("attributed effect instrumentation seam changed");
    return { kind: "effect", source: source.replace(origin, `${origin} globalThis.__journeyArchiveGate?.origin(origin);`) };
  }
}

/** 🔎️ Restricts archive instrumentation to its two unbundled source modules. */
export function archiveGateRequest(url: URL): boolean {
  const path = decodeURI(url.pathname);
  return path.endsWith("/🧳️archive-transfer/🟦️.ts") || path.endsWith("/📥️document-load-effects/🟦️.ts");
}

/** 📦️ Drops representation headers tied to the original compressed response bytes. */
export function archiveGateHeaders(original: Record<string, string>): Record<string, string> {
  const headers = new Headers(original);
  for (const name of ["content-encoding", "content-length", "etag", "last-modified", "content-md5", "content-digest", "repr-digest", "digest", "transfer-encoding"]) headers.delete(name);
  return Object.fromEntries(headers);
}
