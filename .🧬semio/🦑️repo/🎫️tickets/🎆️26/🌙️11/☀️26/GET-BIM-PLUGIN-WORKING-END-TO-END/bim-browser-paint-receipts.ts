export type PaintOwner = Readonly<{ scope: Readonly<{ spaceId: string; documentId: string }>; clientInstanceId: string; verifiedSurfaceId: string; activationGeneration: string; instanceId: number }>;
export type PaintMount = Readonly<{ session: string; sequence: number; type: "mount" | "close"; windowId: string; kind: string; incarnation: string }>;
export type PaintReceipt = PaintOwner & Readonly<{ kind: "browser-actor-mount-paint"; mount: PaintMount; surface: string; revision: number; receipt: readonly number[] }>;
type Applied = PaintOwner & Readonly<{ surface: string; revision: number; receipt: readonly number[] }>;

/** 🪪️ Keys the physical surface within an exact actor activation. */
function surfaceKey(owner: PaintOwner, surface: string): string {
  const { scope, clientInstanceId, verifiedSurfaceId, activationGeneration, instanceId } = owner;
  return JSON.stringify([scope.spaceId, scope.documentId, clientInstanceId, verifiedSurfaceId, activationGeneration, instanceId, surface]);
}

/** 🧷️ Compares receipts from the same surface and activation. */
function samePatch(left: Applied, right: Applied): boolean {
  return left.revision === right.revision && left.receipt.length === right.receipt.length &&
    left.receipt.every((byte, index) => byte === right.receipt[index]);
}

/** 🪟️ Compares exact pane incarnations. */
function sameMount(left: PaintMount, right: PaintMount): boolean {
  return left.session === right.session && left.sequence === right.sequence && left.type === right.type &&
    left.windowId === right.windowId && left.kind === right.kind && left.incarnation === right.incarnation;
}

/** 🖼️ Retains only the applied patch most recently confirmed by the owning Worker. */
export class BrowserPaintReceipts {
  private readonly applied = new Map<string, Applied>();
  private readonly confirmed = new Map<string, PaintReceipt>();

  appliedPatch(value: Applied): void {
    const key = surfaceKey(value, value.surface);
    const previous = this.applied.get(key);
    if (previous && (previous.revision > value.revision || samePatch(previous, value))) return;
    this.applied.set(key, { ...value, scope: { ...value.scope }, receipt: [...value.receipt] });
    this.confirmed.delete(key);
  }

  confirm(value: PaintReceipt): boolean {
    const key = surfaceKey(value, value.surface);
    if (this.confirmed.has(key)) return false;
    return this.confirmPresented(value);
  }

  matchesApplied(value: Applied): boolean {
    const applied = this.applied.get(surfaceKey(value, value.surface));
    return !!applied && samePatch(applied, value);
  }

  confirmPresented(value: PaintReceipt): boolean {
    const key = surfaceKey(value, value.surface);
    if (value.mount.type !== "mount" || value.mount.windowId !== value.surface || !this.matchesApplied(value)) return false;
    this.confirmed.set(key, { ...value, scope: { ...value.scope }, mount: { ...value.mount }, receipt: [...value.receipt] });
    return true;
  }

  get(owner: PaintOwner, mount: PaintMount, revision: number): PaintReceipt | null {
    const value = this.confirmed.get(surfaceKey(owner, mount.windowId));
    if (!value || value.revision !== revision || !sameMount(value.mount, mount)) return null;
    return { ...value, scope: { ...value.scope }, mount: { ...value.mount }, receipt: [...value.receipt] };
  }

  clear(): void {
    this.applied.clear();
    this.confirmed.clear();
  }
}
