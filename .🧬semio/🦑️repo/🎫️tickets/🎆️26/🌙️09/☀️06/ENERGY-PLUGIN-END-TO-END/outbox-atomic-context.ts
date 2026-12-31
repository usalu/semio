import { parseDocumentBackboneTransportMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { AtomicDocumentAssembly } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🧩️atomic-group/🟦️.ts";
import { decodeAtomicDocumentBackboneBatch } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS, type WireAckStage } from "@semio-tech/framework-replication";
import { acknowledgeAtomicHubGroup } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📦️atomic-hub-group/🟦️.ts";
import { admitAtomicEdit, flushMutationsToHubIfReady } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { PENDING_MUTATIONS_QUEUE_LIMIT } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/⚙️constants/🟦️.ts";
import { setStatus } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🚦️document-status/🟦️.ts";
import { outgoing, type AtomicEdit } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📦️atomic-hub-group/🚿️queue/🟦️.ts";
import { artifactScope, artifacts, type ArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import type { CorrelatedSend } from "./outbox-correlated-wire.ts";

const requestIds = Symbol("atomic-request-ids");
type CorrelatedEdit = AtomicEdit & { readonly [requestIds]: readonly string[] };
const current = (state: ArtifactState) => { if (state.closed || artifacts.get(state.runtimeKey) !== state) throw new Error("atomic Hub group: retired document binding"); };
export class AtomicContextOwner {
  private pending: string[] = [];
  private busy = false;
  private failed = false;
  constructor(private readonly state: ArtifactState) {}
  async receive(request: CorrelatedSend): Promise<void> {
  const state = this.state, c = this;
  if (c.busy || c.failed || state.config.documentId !== request.documentId || state.openClientInstanceId !== request.clientInstanceId || (artifactScope(state)?.spaceId ?? null) !== (request.spaceId ?? null) || request.message.kind !== "documentBackbone" || c.pending.includes(request.requestId)) throw new Error("atomic correlation: invalid owner or concurrent part");
  const part = parseDocumentBackboneTransportMessage(request.message.message);
  if (part.kind !== "atomic-part") throw new Error("atomic correlation: atomic part required");
  c.busy = true;
  try {
    current(state);
    const actor = state.actor;
    if (!state.hubActorReady || !actor || state.executionTargetLease?.fields().grant.write !== true) throw new Error("atomic Hub group: write authority");
    const scope = { documentId: state.config.documentId, actor, generation: state.openClientInstanceId };
    let slot = outgoing.get(state);
    if (!slot) { slot = { assembly: null, queue: [], heldBytes: 0, heldMessages: 0, flight: null, retry: null, refused: false }; outgoing.set(state, slot); }
    slot.assembly ??= new AtomicDocumentAssembly(scope, decodeAtomicDocumentBackboneBatch);
    if (state.pendingDocumentBackboneMessages + 1 > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages || state.pendingDocumentBackboneBytes + part.message.length > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes) throw new Error("atomic Hub group: outbox capacity");
    slot.heldBytes += part.message.length; slot.heldMessages += 1;
    state.pendingDocumentBackboneBytes += part.message.length; state.pendingDocumentBackboneMessages += 1;
    const sealed = await slot.assembly.admit(scope, part.part);
    current(state);
    c.pending.push(request.requestId);
    if (!sealed) return;
    if (state.pendingMutations.length + sealed.envelopes.length > PENDING_MUTATIONS_QUEUE_LIMIT) throw new Error("atomic Hub group: mutation queue capacity");
    const edit = admitAtomicEdit(state, sealed.editId, sealed.envelopes, sealed.parts, slot.heldBytes, slot.heldMessages);
    slot.heldBytes = 0; slot.heldMessages = 0;
    Object.defineProperty(edit, requestIds, { value: Object.freeze(c.pending.slice()) }); c.pending = [];
    slot.queue.push(edit);
    setStatus(state, { pendingMutations: state.pendingMutations.length });
    flushMutationsToHubIfReady(state);
  } catch (error) { c.failed = true; throw error; }
  finally { c.busy = false; }
}
  acknowledge(id: number, stages: readonly WireAckStage[]): readonly string[] {
  const state = this.state;
  const slot = outgoing.get(state), edit = slot?.queue[0], matches = slot?.flight?.id === id && slot.flight.socket === state.socket;
  if (!matches || !edit) return [];
  const requests = (edit as Partial<CorrelatedEdit>)[requestIds];
  if (!requests) throw new Error("atomic correlation: unknown edit");
  acknowledgeAtomicHubGroup(state, id, stages);
  if (slot.queue[0] === edit) return [];
  return requests;
  }
}
