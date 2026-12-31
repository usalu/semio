import { sameBrowserDocumentQuery, type BrowserDocumentQueryOwner } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import { parseCheckpointOwnerWireV1, type CheckpointEvidenceV1, type CheckpointReplyV1, type CheckpointRequestV1 } from "./ifc-checkpoint-owner-wire";

type CaptureV1 = { current(): boolean; read(signal: AbortSignal): Promise<CheckpointEvidenceV1> };
type OperationV1 = { owner: BrowserDocumentQueryOwner; abort: AbortController; timer: ReturnType<typeof setTimeout> };

/** 👷 Correlates one actor mailbox's bounded observations with their live owner and cancellation. */
export class CheckpointWorkerOwnerV1 {
  private readonly operations = new Map<number, OperationV1>();
  private lastSequence = 0;
  private closed = false;

  constructor(
    private readonly capture: (owner: BrowserDocumentQueryOwner) => CaptureV1 | null,
    private readonly post: (reply: CheckpointReplyV1) => void,
    private readonly maximum = 16,
    private readonly timeoutMs = 30_000,
  ) {
    if (!Number.isSafeInteger(maximum) || maximum < 1 || maximum > 16 ||
        !Number.isSafeInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 30_000) throw Error("checkpoint-owner.limits");
  }

  observe(input: CheckpointRequestV1): void {
    let request: ReturnType<typeof parseCheckpointOwnerWireV1>;
    try { request = parseCheckpointOwnerWireV1(input); } catch { return; }
    if (request.kind !== "checkpoint-observe" || this.closed || request.sequence <= this.lastSequence) return;
    let captured: CaptureV1 | null;
    try { captured = this.capture(request.owner); if (!captured || !captured.current()) return; } catch { return; }
    if (this.closed || request.sequence <= this.lastSequence) return;
    this.lastSequence = request.sequence;
    if (this.operations.size >= this.maximum) return;

    const held = captured, sequence = request.sequence;
    const operation = { owner: request.owner, abort: new AbortController(), timer: setTimeout(() => this.release(sequence, true), this.timeoutMs) };
    this.operations.set(sequence, operation);
    const current = () => {
      try { return !this.closed && this.operations.get(sequence) === operation && !operation.abort.signal.aborted && held.current(); }
      catch { return false; }
    };
    void (async () => {
      try {
        const value = await held.read(operation.abort.signal);
        if (!current()) return;
        const reply = parseCheckpointOwnerWireV1({ kind: "checkpoint-result", owner: request.owner, sequence, outcome: "answered", evidence: value });
        if (reply.kind === "checkpoint-result" && current()) this.publish(reply);
      } catch {
        if (current()) this.publish({kind:"checkpoint-result", owner:request.owner, sequence, outcome:"refused"});
      } finally {
        if (this.operations.get(sequence) === operation) this.release(sequence, false);
      }
    })();
  }

  cancel(input: CheckpointRequestV1): void {
    let request: ReturnType<typeof parseCheckpointOwnerWireV1>;
    try { request = parseCheckpointOwnerWireV1(input); } catch { return; }
    if (request.kind !== "checkpoint-cancel") return;
    const operation = this.operations.get(request.sequence);
    if (operation && sameBrowserDocumentQuery(operation.owner, request.owner)) this.release(request.sequence, true);
  }

  retire(): void {
    if (this.closed) return;
    this.closed = true;
    for (const sequence of this.operations.keys()) this.release(sequence, true);
  }

  private release(sequence: number, cancel: boolean): void {
    const operation = this.operations.get(sequence);
    if (!operation) return;
    this.operations.delete(sequence);
    clearTimeout(operation.timer);
    if (cancel) operation.abort.abort();
  }

  private publish(reply: CheckpointReplyV1): void {
    try { this.post(reply); } catch {}
  }
}
