import { BrowserPaintReceipts, type PaintMount, type PaintOwner } from "./bim-browser-paint-receipts";

type MountedPaint = PaintMount & Readonly<{ type: "mount" }>;
type OriginalPaint = Readonly<{ mount: MountedPaint; revision: number }>;
type RevisionStore = Readonly<{ getRevisionSnapshot(): number }>;
export type PresentedPaint = Readonly<{ originalPaint: OriginalPaint; isCurrent(): boolean }>;

const banks = new WeakMap<object, BrowserPaintReceipts>();

/** 🗃️ Keeps paint provenance with the current browser actor's exact action mailbox. */
export function browserPaintReceiptsFor(actorActions: object): BrowserPaintReceipts {
  let receipts = banks.get(actorActions);
  if (!receipts) {
    receipts = new BrowserPaintReceipts();
    banks.set(actorActions, receipts);
  }
  return receipts;
}

/** 🖼️ Freezes a confirmed render receipt and checks its survival without minting a new receipt. */
export function captureAppliedBrowserPaint(
  registry: BrowserPaintReceipts,
  owner: PaintOwner,
  mount: PaintMount,
  store: RevisionStore,
  ownsPresentation: () => boolean,
): PresentedPaint | undefined {
  const revision = store.getRevisionSnapshot();
  if (mount.type !== "mount" || !ownsPresentation()) return;
  const selected = registry.get(owner, mount, revision);
  if (!selected) return;
  const capturedMount = Object.freeze({ ...selected.mount, type: "mount" as const });
  const capturedOwner = Object.freeze({ ...owner, scope: Object.freeze({ ...owner.scope }) });
  return {
    originalPaint: Object.freeze({ mount: capturedMount, revision }),
    isCurrent() {
      if (!ownsPresentation() || store.getRevisionSnapshot() !== revision) return false;
      const current = registry.get(capturedOwner, capturedMount, revision);
      return !!current && current.receipt.length === selected.receipt.length &&
        current.receipt.every((byte, index) => byte === selected.receipt[index]);
    },
  };
}
