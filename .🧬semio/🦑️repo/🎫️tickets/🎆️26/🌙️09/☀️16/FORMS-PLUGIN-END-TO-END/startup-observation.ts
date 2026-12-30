/** 🧭️ Ticket-only CDP observations, retaining redirects and unfinished requests. */
export type StartupRequest = { requestId: string; url: string; startedMs: number; status: number | null; source: string; state: "pending" | "completed" | "failed" | "redirected"; bytes: number | null; failure: string | null; contentEncoding: string | null; contentLength: string | null; protocol: string | null };
export type StartupEvent =
  | { kind: "request"; id: string; url: string; at: number; redirect?: boolean }
  | { kind: "response"; id: string; status: number; serviceWorker?: boolean; diskCache?: boolean; prefetchCache?: boolean; contentEncoding?: string | null; contentLength?: string | null; protocol?: string | null }
  | { kind: "cache"; id: string }
  | { kind: "complete"; id: string; bytes: number }
  | { kind: "failed"; id: string; failure: string };

export function startupRequests() {
  const rows: StartupRequest[] = [], active = new Map<string, StartupRequest>();
  return {
    record(event: StartupEvent): void {
      if (event.kind === "request") {
        const previous = active.get(event.id);
        if (previous && event.redirect) previous.state = "redirected";
        const row: StartupRequest = { requestId: event.id, url: event.url, startedMs: event.at, status: null, source: "network-or-unknown", state: "pending", bytes: null, failure: null, contentEncoding: null, contentLength: null, protocol: null };
        rows.push(row); active.set(event.id, row); return;
      }
      const row = active.get(event.id);
      if (!row) return;
      switch (event.kind) {
        case "response": row.status = event.status; row.contentEncoding = event.contentEncoding ?? null; row.contentLength = event.contentLength ?? null; row.protocol = event.protocol ?? null; row.source = event.serviceWorker ? "service-worker" : event.diskCache ? "disk-cache" : event.prefetchCache ? "prefetch-cache" : row.source; break;
        case "cache": if (row.source === "network-or-unknown") row.source = "browser-cache"; break;
        case "complete": row.state = "completed"; row.bytes = event.bytes; active.delete(event.id); break;
        case "failed": row.state = "failed"; row.failure = event.failure; active.delete(event.id); break;
      }
    },
    snapshot() {
      const copy = rows.map(row => ({ ...row }));
      return { requests: copy, counts: { total: copy.length, completed: copy.filter(row => row.state === "completed").length, failed: copy.filter(row => row.state === "failed").length, incomplete: copy.filter(row => row.state === "pending").length, redirected: copy.filter(row => row.state === "redirected").length }, encodedBytesCompleted: copy.reduce((sum, row) => sum + (row.bytes ?? 0), 0) };
    },
  };
}

export function stagedManifest(value: unknown, expected: string) {
  if (!value || typeof value !== "object" || !("release" in value) || value.release !== expected || !("files" in value) || !Array.isArray(value.files)) throw Error("served manifest does not match expected release");
  const cores = value.files.filter((item: any) => typeof item?.path === "string" && item.path.endsWith("/semio_hub_forms_component.core.wasm.gz.bin") && item.load === "startup");
  if (cores.length !== 1) throw Error("expected exactly one startup Forms core");
  const core = cores[0];
  if (!core.path.startsWith(`/r/${expected}/`) || !Number.isSafeInteger(core.bytes) || core.bytes <= 0 || typeof core.encoding !== "string" || typeof core.sha256 !== "string" || !Array.isArray(core.parts) || core.parts.length === 0 || !core.parts.every((part: any) => typeof part.path === "string" && part.path.startsWith(`/r/${expected}/`) && Number.isSafeInteger(part.bytes) && part.bytes > 0) || new Set(core.parts.map((part: any) => part.path)).size !== core.parts.length || core.parts.reduce((sum: number, part: any) => sum + part.bytes, 0) !== core.bytes) throw Error("invalid or mismatched startup core parts");
  return { release: expected, corePath: core.path as string, coreBytes: core.bytes as number, encoding: core.encoding as string, sha256: core.sha256 as string, parts: core.parts.map((part: any) => ({ path: part.path as string, bytes: part.bytes as number })) };
}
