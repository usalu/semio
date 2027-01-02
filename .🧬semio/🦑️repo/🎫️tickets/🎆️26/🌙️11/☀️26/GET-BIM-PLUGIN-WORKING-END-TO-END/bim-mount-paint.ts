export type PaintMount = Readonly<{ session: string; sequence: number; type: "mount" | "close"; windowId: string; kind: string; incarnation: string }>;
export type PaintReceiver = Readonly<{ current(windowId: string): PaintMount | null; paint(mount: PaintMount, revision: number): boolean }>;
type Offer = Readonly<{ scope: Readonly<{ spaceId: string; documentId: string }>; verifiedSurfaceId: string; activationGeneration: string; instanceId: number; receipt: readonly number[]; patches: readonly Readonly<{ surface: string; revision: number }>[] }>;
type Result = Omit<Offer, "patches"> & Readonly<{ verdicts: readonly Readonly<{ surface: string; revision: number; outcome: "acknowledged" | "rejected" }>[] }>;

/** 🖼️ Captures mount identities before the browser receives this exact patch offer. */
export function bindMountPaint(receiver: PaintReceiver | null, offer: Offer) {
  const mounts = offer.patches.map(patch => receiver?.current(patch.surface) ?? null);
  const patches = offer.patches.map(({surface, revision}) => ({surface, revision}));
  const receipt = [...offer.receipt];
  const owner = { ...offer.scope, verifiedSurfaceId: offer.verifiedSurfaceId, activationGeneration: offer.activationGeneration, instanceId: offer.instanceId };
  let consumed = false;
  return (result: Result): void => {
    if (consumed) return;
    if (owner.spaceId !== result.scope.spaceId || owner.documentId !== result.scope.documentId || owner.verifiedSurfaceId !== result.verifiedSurfaceId || owner.activationGeneration !== result.activationGeneration || owner.instanceId !== result.instanceId || receipt.length !== result.receipt.length || receipt.some((byte, i) => byte !== result.receipt[i]) || patches.length !== result.verdicts.length || patches.some((patch, i) => patch.surface !== result.verdicts[i]?.surface || result.verdicts[i]?.outcome === "acknowledged" && patch.revision !== result.verdicts[i]?.revision)) return;
    consumed = true;
    for (let i = 0; i < patches.length; i++) {
      const mount = mounts[i], verdict = result.verdicts[i]!;
      if (mount && verdict.outcome === "acknowledged") receiver?.paint(mount, verdict.revision);
    }
  };
}
