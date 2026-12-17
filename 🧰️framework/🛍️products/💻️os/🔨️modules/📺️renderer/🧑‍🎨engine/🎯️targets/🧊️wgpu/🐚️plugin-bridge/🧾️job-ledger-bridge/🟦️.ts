/** 🧾️ Carries the facts the plugin drive of this worker states about its spawned jobs into the Rust job ledger the Task Manager lists, and the Cancel press of a row back to the drive: each way is a push, nothing polls. */
import { encodeSpawnedJobEventV1, subscribeSpawnedJobEventsV1 } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🧵️spawned-job/🧾️job-events/🟦️.ts";
import { cancelIsolatedJobByLedgerKey } from "../🎛️contributions-and-effects/🟦️.ts";

/** 🔌️ The global the Rust ledger calls to cancel the job of a row (`semioCancelSpawnedJob(key)`, `🧊️renderer/🦀️.rs`). */
export type SpawnedJobCancelDoor = { semioCancelSpawnedJob?: (ledgerKey: string) => void };

/** 🔌️ Installs both pushes; `apply` is the renderer's `semioWgpuApplySpawnedJobEvent`. Returns the uninstall. */
export function installSpawnedJobLedgerBridge(apply: (event: Uint8Array) => boolean, door: SpawnedJobCancelDoor = globalThis as SpawnedJobCancelDoor): () => void {
  const unsubscribe = subscribeSpawnedJobEventsV1((event) => { apply(encodeSpawnedJobEventV1(event)); });
  const cancel = (ledgerKey: string): void => { cancelIsolatedJobByLedgerKey(ledgerKey); };
  door.semioCancelSpawnedJob = cancel;
  return () => { unsubscribe(); if (door.semioCancelSpawnedJob === cancel) delete door.semioCancelSpawnedJob; };
}
