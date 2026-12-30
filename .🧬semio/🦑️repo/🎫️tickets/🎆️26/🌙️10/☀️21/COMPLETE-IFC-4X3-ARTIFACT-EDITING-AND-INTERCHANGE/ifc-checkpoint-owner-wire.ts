import { parseBrowserDocumentQueryOwner, sameBrowserDocumentQuery, type BrowserDocumentQueryOwner } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";

export type CheckpointEvidenceV1 = Readonly<{ spaceId: string; documentId: string; checkpointId: string; descriptorDigestV1: string; head: number; aggregateSha256: string }>;
export type CheckpointRequestV1 = Readonly<{ kind: "checkpoint-observe" | "checkpoint-cancel"; owner: BrowserDocumentQueryOwner; sequence: number }>;
export type CheckpointReplyV1 = Readonly<{ kind: "checkpoint-result"; owner: BrowserDocumentQueryOwner; sequence: number; outcome: "answered"; evidence: CheckpointEvidenceV1 }> | Readonly<{ kind: "checkpoint-result"; owner: BrowserDocumentQueryOwner; sequence: number; outcome: "refused" | "cancelled" }>;

function exact(value: unknown, keys: readonly string[]): Record<string, unknown> {
  if (!value || typeof value !== "object" || Array.isArray(value) || Object.getPrototypeOf(value) !== Object.prototype || Object.keys(value).sort().join(",") !== [...keys].sort().join(",")) throw Error("checkpoint-wire.fields");
  return value as Record<string, unknown>;
}
function sequence(value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 1) throw Error("checkpoint-wire.sequence");
  return value;
}
function evidence(value: unknown, owner: BrowserDocumentQueryOwner): CheckpointEvidenceV1 {
  const x = exact(value, ["spaceId", "documentId", "checkpointId", "descriptorDigestV1", "head", "aggregateSha256"]);
  if (x.spaceId !== owner.spaceId || x.documentId !== owner.documentId || typeof x.head !== "number" || !Number.isSafeInteger(x.head) || x.head < 0 ||
    [x.checkpointId, x.descriptorDigestV1, x.aggregateSha256].some(v => typeof v !== "string" || !/^[0-9a-f]{64}$/u.test(v))) throw Error("checkpoint-wire.evidence");
  return x as unknown as CheckpointEvidenceV1;
}

/** 🪪 Parses a closed owner-bound request or reply. */
export function parseCheckpointOwnerWireV1(value: unknown): CheckpointRequestV1 | CheckpointReplyV1 {
  if (!value || typeof value !== "object") throw Error("checkpoint-wire.fields");
  const kind = (value as Record<string, unknown>).kind;
  if (kind === "checkpoint-observe" || kind === "checkpoint-cancel") {
    const x = exact(value, ["kind", "owner", "sequence"]);
    return { kind, owner: parseBrowserDocumentQueryOwner(x.owner), sequence: sequence(x.sequence) };
  }
  if (kind === "checkpoint-result") {
    const outcome = (value as Record<string, unknown>).outcome;
    if (outcome !== "answered" && outcome !== "refused" && outcome !== "cancelled") throw Error("checkpoint-wire.outcome");
    const x = exact(value, outcome === "answered" ? ["kind", "owner", "sequence", "outcome", "evidence"] : ["kind", "owner", "sequence", "outcome"]);
    const owner = parseBrowserDocumentQueryOwner(x.owner), seq = sequence(x.sequence);
    return outcome === "answered" ? { kind, owner, sequence: seq, outcome, evidence: evidence(x.evidence, owner) } : { kind, owner, sequence: seq, outcome };
  }
  throw Error("checkpoint-wire.kind");
}

/** 📮 Correlates bounded requests to one exact actor incarnation and retires late replies. */
export class CheckpointOwnerMailboxV1 {
  private sequence = 0;
  private closed = false;
  private readonly pending = new Map<number, { owner: BrowserDocumentQueryOwner; finish(value: CheckpointReplyV1 | undefined): void; timer: ReturnType<typeof setTimeout>; detach(): void }>();
  constructor(private readonly send: (value: CheckpointRequestV1) => void, private readonly timeoutMs = 30_000, private readonly maximum = 16) {}
  observe(owner: BrowserDocumentQueryOwner, signal: AbortSignal): Promise<CheckpointReplyV1 | undefined> {
    if (this.closed || signal.aborted || this.pending.size >= this.maximum || this.sequence >= Number.MAX_SAFE_INTEGER) return Promise.resolve(undefined);
    const parsed = parseCheckpointOwnerWireV1({ kind: "checkpoint-observe", owner, sequence: ++this.sequence });
    if (parsed.kind !== "checkpoint-observe") throw Error("checkpoint-wire.kind");
    return new Promise(resolve => {
      const finish = (value: CheckpointReplyV1 | undefined) => { const row = this.pending.get(parsed.sequence); if (!row) return; this.pending.delete(parsed.sequence); clearTimeout(row.timer); row.detach(); resolve(value); };
      const cancel = () => { if (!this.pending.has(parsed.sequence)) return; try { this.send({ kind: "checkpoint-cancel", owner: parsed.owner, sequence: parsed.sequence }); } catch {} finally { finish(undefined); } };
      const timer = setTimeout(cancel, this.timeoutMs);
      signal.addEventListener("abort", cancel, { once: true });
      this.pending.set(parsed.sequence, { owner: parsed.owner, finish, timer, detach: () => signal.removeEventListener("abort", cancel) });
      if (signal.aborted) { cancel(); return; }
      try { this.send(parsed); } catch { finish(undefined); }
    });
  }
  settle(value: unknown): boolean {
    let reply: ReturnType<typeof parseCheckpointOwnerWireV1>;
    try { reply = parseCheckpointOwnerWireV1(value); } catch { return false; }
    if (reply.kind !== "checkpoint-result") return false;
    const pending = this.pending.get(reply.sequence);
    if (!pending || !sameBrowserDocumentQuery(pending.owner, reply.owner)) return false;
    pending.finish(reply); return true;
  }
  close(): void {
    if (this.closed) return;
    this.closed = true;
    for (const [sequence, row] of this.pending) {
      try { this.send({ kind: "checkpoint-cancel", owner: row.owner, sequence }); } catch {} finally { row.finish(undefined); }
    }
  }
}
