/** 🛂️ Keeps one signed picker transfer and its pending guest crossing within the reservation lifetime. */
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework/actor/page";
import type { ShardCommandIngressPage } from "@semio-tech/framework-actor/shard-client";
import type { BrowserActorActionCommitReceiptV1, SignedOriginalMediaFrame, SignedOriginalMediaInput, SignedOriginalMediaReceipt } from "@semio-tech/framework/browser-bundle/action-handoff";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import { SignedOriginalMediaOwner, type SignedOriginalMediaLoan } from "./🟦️.ts";
import { readSignedOriginalMediaAck, type SignedOriginalMediaAckIdentity, type SignedOriginalMediaAck } from "./ack.ts";

type Crossing = Readonly<{ events: BrowserActorChildValue[]; page?: ShardCommandIngressPage }>;
type Pending = { frame: SignedOriginalMediaFrame; identity: SignedOriginalMediaAckIdentity; offer: boolean; previous?: SignedOriginalMediaAckIdentity };
type Transfer = { extent: number; nextPage: number; begun: boolean; pending?: Pending };
type Completion = Readonly<{ receipt: SignedOriginalMediaReceipt; commit: BrowserActorActionCommitReceiptV1 | null }>;
type Step = (crossing: Crossing | undefined, observe: (ingress: unknown) => boolean) => Promise<void>;
const TURN_LIMIT = 16;

function sameFrame(a: SignedOriginalMediaFrame, b: SignedOriginalMediaFrame): boolean {
  if (a.phase === "begin" && b.phase === "begin") return a.extent === b.extent && a.name === b.name && a.mediaType === b.mediaType;
  if (a.phase === "page" && b.phase === "page") return a.index === b.index && a.bytes.length === b.bytes.length && a.bytes.every((byte, index) => byte === b.bytes[index]);
  if (a.phase === "complete" && b.phase === "complete") return a.preview === b.preview;
  return a.phase === "cancel" && b.phase === "cancel";
}

function crossing({ frame, identity }: Pending): Crossing {
  const { loan, owner, seq, kind, extent } = identity;
  if (frame.phase === "page") {
    const bytes = Uint8Array.from(frame.bytes);
    return { events: [], page: {
      cursor: { owner, seq, kind, generation: BigInt("0x" + loan.generation), instance: loan.instanceId, commandIndex: 0,
        commandCount: 1, itemCount: 1, metadata: extent, pageIndex: frame.index, pageCount: Math.ceil(extent / ACTOR_BYTE_PAGE_BYTES) },
      bytes,
    } };
  }
  const control: BrowserActorChildValue = frame.phase === "begin" ? { tag: frame.phase, val: { name: frame.name, mediaType: frame.mediaType } } : frame.phase === "complete" ? { tag: frame.phase, val: { preview: frame.preview === true } } : { tag: frame.phase };
  return { events: [{ tag: "original-media-control", val: { loan, owner, seq, kind, extent, control } }] };
}

export class SignedOriginalMediaTransfer {
  private transfer: Transfer | undefined;
  private readonly owner: SignedOriginalMediaOwner;
  constructor(owner: SignedOriginalMediaOwner) { this.owner = owner; }

  register(issued: unknown, actionSequence: number): void {
    this.owner.register(issued, actionSequence);
  }

  private prepare(input: SignedOriginalMediaInput): { transfer: Transfer; pending: Pending } {
    const { frame, issued } = input;
    const lease = this.owner.verify(issued);
    const previous = this.transfer?.pending;
    if (previous && sameFrame(previous.frame, frame)) return { transfer: this.transfer!, pending: previous };
    if (previous?.frame.phase === "complete" && previous.frame.preview === true &&
        frame.phase === "complete" && frame.preview === undefined) {
      previous.frame = frame;
      previous.offer = true;
      return { transfer: this.transfer!, pending: previous };
    }
    if (previous && frame.phase !== "cancel") throw new Error("signed-original-media.pending-frame");
    let transfer = this.transfer;
    if (frame.phase === "begin") {
      this.owner.open(issued);
      transfer = { extent: frame.extent, nextPage: 0, begun: false };
    } else if (frame.phase === "cancel") {
      this.owner.cancel(issued);
      transfer ??= { extent: 0, nextPage: 0, begun: false };
    } else {
      if (!transfer?.begun) throw new Error("signed-original-media.missing-begin");
      if (frame.phase === "page") {
        const remaining = transfer.extent - frame.index * ACTOR_BYTE_PAGE_BYTES;
        if (frame.index !== transfer.nextPage || remaining <= 0 ||
            frame.bytes.length !== Math.min(ACTOR_BYTE_PAGE_BYTES, remaining)) throw new Error("signed-original-media.page-order");
      } else if (transfer.nextPage !== Math.ceil(transfer.extent / ACTOR_BYTE_PAGE_BYTES)) throw new Error("signed-original-media.incomplete");
    }
    const identity = {
      loan: lease.issued.loan, owner: BigInt(lease.issued.loan.instanceId), seq: BigInt(lease.actionSequence), kind: lease.issued.kind,
      extent: transfer.extent, phase: frame.phase, ...(frame.phase === "page" ? { pageIndex: frame.index } : {}),
    };
    const pending = { frame, identity, offer: true, ...(previous ? { previous: previous.identity } : {}) };
    transfer.pending = pending;
    this.transfer = transfer;
    return { transfer, pending };
  }

  async advance(input: SignedOriginalMediaInput, step: Step): Promise<Completion> {
    const { transfer, pending } = this.prepare(input);
    const { frame, identity } = pending;
    let receipt: SignedOriginalMediaAck = { result: "pending" };
    for (let turn = 0; turn < TURN_LIMIT; ++turn) {
      this.owner.verify(input.issued);
      const offer = pending.offer;
      const observation: { ack?: SignedOriginalMediaAck } = {};
      await step(offer ? crossing(pending) : undefined, ingress => {
        if (typeof ingress === "object" && ingress !== null && "kind" in ingress && ingress.kind === 5) throw new Error("signed-original-media.guest-ingress-fault");
        let ack: SignedOriginalMediaAck | undefined;
        try {
          ack = readSignedOriginalMediaAck(ingress, identity);
        } catch (failure) {
          if (!pending.previous || !(failure instanceof Error) || failure.message !== "signed-original-media.foreign-ack" ||
              readSignedOriginalMediaAck(ingress, pending.previous) === undefined) throw failure;
          return false;
        }
        if (ack?.preview !== undefined && (frame.phase !== "complete" || frame.preview !== true)) throw new Error("signed-original-media.preview-not-negotiated");
        if (ack !== undefined) observation.ack = ack;
        return ack?.preview !== undefined;
      });
      this.owner.verify(input.issued);
      receipt = observation.ack ?? { result: "pending" };
      const { result } = receipt;
      pending.offer = result === "retry" || (frame.phase === "complete" && frame.preview === true && result === "pending") || (observation.ack === undefined && offer && frame.phase === "page");
      if (receipt.preview !== undefined || result === "accepted" || result === "stale" || result === "refused") break;
    }
    const { result, commit, preview } = receipt;
    if (result === "pending") pending.offer = true;
    if (result === "accepted") {
      transfer.pending = undefined;
      if (frame.phase === "begin") transfer.begun = true;
      if (frame.phase === "page") ++transfer.nextPage;
      if (frame.phase === "complete" || frame.phase === "cancel") this.retire();
    } else if (result === "stale" && frame.phase === "cancel" || result === "refused" && frame.phase === "complete") {
      this.retire();
    } else if (result === "stale" || result === "refused") {
      transfer.pending = undefined;
    }
    return {
      receipt: {
        operationId: identity.loan.operationId, phase: identity.phase,
        ...(identity.pageIndex === undefined ? {} : { pageIndex: identity.pageIndex }), result,
        ...(preview === undefined ? {} : { preview }),
      },
      commit: commit ?? null,
    };
  }

  retire(): void {
    this.transfer = undefined;
    this.owner.retire();
  }
}
