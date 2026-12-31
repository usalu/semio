import { parseSignedOriginalMediaPreview, type SignedOriginalMediaPreview, type BrowserActorActionCommitReceiptV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { SignedOriginalMediaLoan } from "./🟦️.ts";

export type SignedOriginalMediaAckIdentity = Readonly<{
  loan: SignedOriginalMediaLoan["loan"];
  owner: bigint;
  seq: bigint;
  kind: number;
  extent: number;
  phase: "begin" | "page" | "complete" | "cancel";
  pageIndex?: number;
}>;
export type SignedOriginalMediaAckResult = "retry" | "pending" | "accepted" | "stale" | "refused";
export type SignedOriginalMediaAck = Readonly<{ result: SignedOriginalMediaAckResult; commit?: BrowserActorActionCommitReceiptV1; preview?: SignedOriginalMediaPreview }>;

const u64 = (value: unknown): value is bigint => typeof value === "bigint" && value >= 0n && value <= 0xffffffffffffffffn;

const fail = (): never => { throw new Error("signed-original-media.invalid-ack"); };
const record = (value: unknown): Record<string, unknown> => {
  if (!value || typeof value !== "object" || Array.isArray(value) || value instanceof Uint8Array) return fail();
  return value as Record<string, unknown>;
};
const option = (value: unknown): unknown => {
  if (value === null || value === undefined) return undefined;
  if (typeof value !== "object" || Array.isArray(value)) return value;
  const item = record(value);
  if (!Object.hasOwn(item, "tag")) return value;
  if (item.tag === "none" && Object.keys(item).length === 1) return undefined;
  if (item.tag === "some" && Object.keys(item).length === 2 && Object.hasOwn(item, "val")) return item.val;
  return fail();
};

/** 📥️ Reads the signed guest's WIT command-ingress acknowledgement for one exact crossing. */
export function readSignedOriginalMediaAck(value: unknown, expected: SignedOriginalMediaAckIdentity): SignedOriginalMediaAck | undefined {
  const ingress = record(value);
  if (!Number.isInteger(ingress.kind) || Number(ingress.kind) < 0 || Number(ingress.kind) > 5 || !Object.hasOwn(ingress, "originalMediaAck")) return fail();
  const raw = option(ingress.originalMediaAck);
  if (raw === undefined) return undefined;
  const ack = record(raw), loan = record(ack.loan), pageIndex = option(ack.pageIndex);
  const match = loan.operationId === expected.loan.operationId && loan.generation === expected.loan.generation &&
    loan.instanceId === expected.loan.instanceId && loan.documentId === expected.loan.documentId && loan.baseRevision === expected.loan.baseRevision &&
    ack.owner === expected.owner && ack.seq === expected.seq && ack.kind === expected.kind && ack.extent === expected.extent &&
    ack.phase === expected.phase && pageIndex === expected.pageIndex;
  if (!match) throw new Error("signed-original-media.foreign-ack");
  const result = ack.result;
  if (result !== "retry" && result !== "pending" && result !== "accepted" && result !== "stale" && result !== "refused") return fail();
  const rawCommit = option(ack.commit);
  const rawPreview = option(ack.preview);
  if (rawPreview !== undefined) {
    if (expected.phase !== "complete" || result !== "pending" || rawCommit !== undefined) return fail();
    const preview = record(rawPreview);
    if (Object.keys(preview).length !== 3 || !(preview.bytes instanceof Uint8Array) || preview.bytes.length > 4096) return fail();
    return { result, preview: parseSignedOriginalMediaPreview({ extent: preview.extent, offset: preview.offset, bytes: Array.from(preview.bytes) }) };
  }
  if (rawCommit === undefined) return { result };
  const commit = record(rawCommit);
  if (expected.phase !== "complete" || result !== "accepted" || Object.keys(commit).length !== 2 ||
      !u64(commit.operation) || !u64(commit.revision)) return fail();
  return { result, commit: { operation: commit.operation.toString(10), revision: commit.revision.toString(10) } };
}
