import { sameBrowserDocumentQuery, type BrowserDocumentQueryOwner } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import { parseCheckpointOwnerWireV1, type CheckpointEvidenceV1, type CheckpointReplyV1, type CheckpointRequestV1 } from "./ifc-checkpoint-owner-wire";

type CaptureV1 = { current(): boolean; read(signal: AbortSignal): Promise<CheckpointEvidenceV1> };
type OperationV1 = { owner: BrowserDocumentQueryOwner; abort: AbortController };

/** 👷 Correlates one worker's bounded observations with their live owner and cancellation. */
export class CheckpointWorkerOwnerV1 {
  private readonly operations = new Map<number, OperationV1>();
  private closed = false;
  constructor(private readonly capture: (owner: BrowserDocumentQueryOwner) => CaptureV1 | null, private readonly post: (reply: CheckpointReplyV1) => void, private readonly maximum = 16) {}
  observe(input: CheckpointRequestV1): void {
    let request: ReturnType<typeof parseCheckpointOwnerWireV1>;
    try { request = parseCheckpointOwnerWireV1(input); } catch { return; }
    if (request.kind !== "checkpoint-observe" || this.closed || this.operations.has(request.sequence) || this.operations.size >= this.maximum) return;
    let captured: CaptureV1 | null;
    try { captured = this.capture(request.owner); if (!captured || !captured.current()) return; } catch { return; }
    const held = captured;
    const operation = { owner: request.owner, abort: new AbortController() };
    this.operations.set(request.sequence, operation);
    const current = () => { try { return !this.closed && this.operations.get(request.sequence) === operation && !operation.abort.signal.aborted && held.current(); } catch { return false; } };
    void (async () => {
      try {
        const value = await held.read(operation.abort.signal);
        if (!current()) return;
        const reply = parseCheckpointOwnerWireV1({ kind: "checkpoint-result", owner: request.owner, sequence: request.sequence, outcome: "answered", evidence: value });
        if (reply.kind === "checkpoint-result" && current()) this.post(reply);
      } catch {
        if (current()) this.post({kind:"checkpoint-result", owner:request.owner, sequence:request.sequence, outcome:"refused"});
      } finally {
        if (this.operations.get(request.sequence) === operation) this.operations.delete(request.sequence);
      }
    })();
  }
  cancel(input: CheckpointRequestV1): void {
    let request: ReturnType<typeof parseCheckpointOwnerWireV1>;
    try { request = parseCheckpointOwnerWireV1(input); } catch { return; }
    if (request.kind !== "checkpoint-cancel") return;
    const operation = this.operations.get(request.sequence);
    if (!operation || !sameBrowserDocumentQuery(operation.owner, request.owner)) return;
    this.operations.delete(request.sequence);
    operation.abort.abort();
  }
  retire(): void {
    if (this.closed) return;
    this.closed = true;
    for (const operation of this.operations.values()) operation.abort.abort();
    this.operations.clear();
  }
}
