/** 📬️ Adapts the Repo watcher's event stream to the OS-owned Studio event contract. */
export type StudioWatchEventV1 = { version: 1; overflow: boolean; paths: { path: string; directory: boolean }[] };

/** 🔄️ Converts a ready, batch or loss frame; an unrepresentable change forces a rescan. */
export function studioWatchEventV1(frame: unknown): StudioWatchEventV1 | null {
  if (!frame || typeof frame !== "object" || Array.isArray(frame)) throw new Error("Invalid Repo watcher frame");
  const row = frame as Record<string, unknown>;
  if (row.v !== 1) throw new Error("Invalid Repo watcher version");
  if (row.t === "ready") return null;
  if (row.t === "lost") return { version: 1, overflow: true, paths: [] };
  if (row.t !== "batch" || !Array.isArray(row.c)) throw new Error("Invalid Repo watcher batch");
  if (row.c.length > 4096) return { version: 1, overflow: true, paths: [] };
  const paths: StudioWatchEventV1["paths"] = [];
  for (const change of row.c) {
    if (!Array.isArray(change) || change.length !== 3 || typeof change[0] !== "string" || ![0, 1].includes(change[1]) || typeof change[2] !== "string") throw new Error("Invalid Repo watcher change");
    const path = change[2];
    if (!path || path.length > 4096 || path.includes("\\") || path.includes(":") || path.includes("\0") || path.split("/").some((part: string) => !part || part === "." || part === "..")) return { version: 1, overflow: true, paths: [] };
    paths.push({ path, directory: change[1] === 1 });
  }
  const event: StudioWatchEventV1 = { version: 1, overflow: false, paths };
  return Buffer.byteLength(JSON.stringify(event), "utf8") > 1 << 20 ? { version: 1, overflow: true, paths: [] } : event;
}
