/** 🧾️ The facts of a spawned job's life as the drive states them, in the order they happened: a host that keeps a task list replays them and never edits a row in place (`🧬️schema/🔣️.json`, Rust `JobEvent`). */

export type SpawnedJobEventV1 =
  | { readonly event: "started"; readonly key: string; readonly pluginId: string; readonly actorId: string; readonly instanceId: number; readonly job: string; readonly kind: string; readonly atMs: number }
  | { readonly event: "stepped"; readonly key: string; readonly steps: number; readonly progressed: boolean; readonly atMs: number }
  | { readonly event: "waiting" | "resumed" | "finished"; readonly key: string };

const listeners = new Set<(event: SpawnedJobEventV1) => void>();

/** 👂️ Hears every job event in order; returns its own unsubscribe. */
export function subscribeSpawnedJobEventsV1(listener: (event: SpawnedJobEventV1) => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** 📣️ States one job event to every listener; a listener that throws never stops the drive. */
export function emitSpawnedJobEventV1(event: SpawnedJobEventV1): void {
  for (const listener of [...listeners]) try { listener(event); } catch { continue; }
}

/** 📦️ The wire bytes of one event, the JSON the Rust ledger decodes. */
export function encodeSpawnedJobEventV1(event: SpawnedJobEventV1): Uint8Array {
  return new TextEncoder().encode(JSON.stringify(event));
}
