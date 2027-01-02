import { BrowserPaintReceipts, type PaintMount, type PaintOwner, type PaintReceipt } from "./bim-browser-paint-receipts";

type Binding = Omit<PaintReceipt,"kind"> & Readonly<{ challenge: string }>;
export type MountPaintChallengeV1 = Binding & Readonly<{ kind: "browser-actor-mount-paint-challenge" }>;
export type MountPaintChallengeAckV1 = Binding & Readonly<{ kind: "browser-actor-mount-paint-challenge-ack" }>;
export type MountPaintChallengeConfirmedV1 = Binding & Readonly<{ kind: "browser-actor-mount-paint-challenge-confirmed" }>;
type Pending = { offer: MountPaintChallengeV1; presented?: () => boolean };

/** 🪪️ Checks the exact actor that owns a mounted presentation. */
function sameOwner(left: PaintOwner, right: PaintOwner) {
  return left.scope.spaceId === right.scope.spaceId && left.scope.documentId === right.scope.documentId &&
    left.clientInstanceId === right.clientInstanceId && left.verifiedSurfaceId === right.verifiedSurfaceId &&
    left.activationGeneration === right.activationGeneration && left.instanceId === right.instanceId;
}

/** 🪟️ Checks the full mount transition without substituting a later incarnation. */
function sameMount(left: PaintMount, right: PaintMount) {
  return left.session === right.session && left.sequence === right.sequence && left.type === right.type &&
    left.windowId === right.windowId && left.kind === right.kind && left.incarnation === right.incarnation;
}

/** 🧷️ Checks the exact patch and challenge that the browser presented. */
function sameBinding(left: Binding, right: Binding) {
  return left.challenge === right.challenge && sameOwner(left, right) && sameMount(left.mount, right.mount) &&
    left.revision === right.revision && left.surface === right.surface && left.receipt.length === right.receipt.length &&
    left.receipt.every((byte, index) => byte === right.receipt[index]);
}

/** 🖼️ Bridges a Worker challenge to the layout commit of its exact rendered pane. */
export class BrowserFirstPaint {
  private readonly pending = new Map<string, Pending>();

  constructor(private readonly receipts: BrowserPaintReceipts) {}

  offer(value: MountPaintChallengeV1): boolean {
    if (value.mount.type !== "mount" || value.mount.windowId !== value.surface || !this.receipts.matchesApplied(value) ||
        this.receipts.get(value, value.mount, value.revision)) return false;
    const offer = { ...value, scope: { ...value.scope }, mount: { ...value.mount }, receipt: [...value.receipt] };
    this.pending.set(value.surface, { offer });
    return true;
  }

  capture(owner: PaintOwner, mount: PaintMount, revision: number, current: () => boolean, send: (ack: MountPaintChallengeAckV1) => boolean): (() => boolean) | undefined {
    const row = this.pending.get(mount.windowId);
    if (!row || row.offer.revision !== revision || !sameOwner(row.offer, owner) || !sameMount(row.offer.mount, mount)) return;
    return () => {
      if (row.presented || this.pending.get(mount.windowId) !== row || !current() || !this.receipts.matchesApplied(row.offer)) return false;
      row.presented = current;
      let sent = false;
      try {
        sent = send({ ...row.offer, kind: "browser-actor-mount-paint-challenge-ack" });
        return sent;
      } finally {
        if (!sent) delete row.presented;
      }
    };
  }

  confirm(value: MountPaintChallengeConfirmedV1): boolean {
    const row = this.pending.get(value.surface);
    if (!row?.presented?.() || !sameBinding(row.offer, value)) return false;
    this.pending.delete(value.surface);
    const { challenge: _, ...receipt } = value;
    return this.receipts.confirmPresented({ ...receipt, kind: "browser-actor-mount-paint" });
  }
}
