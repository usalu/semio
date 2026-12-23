/** 🔗️ Which durable writer an open document holds, and which rows share one stored record. A leaf, so the outbox and the
 * atomic group path both reach it. */
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import type { ArtifactState } from "../../../🧾️document-state/🟦️.ts";
import type { DurableWriter } from "../🟦️.ts";

const writers = new WeakMap<ArtifactState, DurableWriter>();

/** 🧲️ Rows stored together as one record: releasing any of them releases the record. */
export const groupedRecordIds = new WeakMap<MutationEnvelope, string>();

export const atomicRecordId = (editId: string): string => `atomic:${editId}`;

export function bindDurableOutbox(state: ArtifactState, writer: DurableWriter): void {
  writers.set(state, writer);
}

export function durableOutboxBound(state: ArtifactState): DurableWriter | undefined {
  return writers.get(state);
}
