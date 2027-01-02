import { encodeActorUiPatchReceipt } from "../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts";
import type { PostEpochFreshRender, PostEpochPaintOwner } from "../🗃️state/post-epoch-paint.ts";

export type PaneRenderOutcome =
  | PostEpochFreshRender
  | (Omit<PostEpochFreshRender, "kind"> & Readonly<{ kind: "unchanged" }>)
  | Readonly<{ kind: "pending" | "rejected" }>;

const maximumU64 = 0xffffffffffffffffn;
const maximumRevision = BigInt(Number.MAX_SAFE_INTEGER);
function record(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : null;
}
function exact(value: unknown, keys: readonly string[]): Record<string, unknown> | null {
  const shape = record(value);
  return shape && Object.keys(shape).length === keys.length && keys.every(key => Object.hasOwn(shape, key)) ? shape : null;
}
function positive(value: unknown, limit = maximumU64): value is bigint {
  return typeof value === "bigint" && value > 0n && value <= limit;
}
function matchesLifetime(value: unknown, expected: PostEpochPaintOwner["lifetime"]): boolean {
  const life = exact(value, ["activationGeneration", "instanceId", "guestLifetime"]);
  return !!life && life.activationGeneration === expected.activationGeneration &&
    life.instanceId === expected.instanceId && life.guestLifetime === expected.guestLifetime;
}
function matchesRequest(value: unknown, owner: PostEpochPaintOwner, refreshId: bigint): boolean {
  const request = exact(value, ["lifetime", "transitionSequence", "paneEpoch", "refreshId", "windowId", "windowKindId"]);
  return !!request && matchesLifetime(request.lifetime, owner.lifetime) &&
    request.transitionSequence === BigInt(owner.mount.sequence) && request.paneEpoch === owner.paneEpoch &&
    request.refreshId === refreshId && request.windowId === owner.mount.windowId && request.windowKindId === owner.mount.kind;
}

/** 🪪 Lifts one dedicated guest turn's render result for its issued refresh identity. */
export function readPaneRenderOutcome(turn: unknown, owner: PostEpochPaintOwner, refreshId: bigint): PaneRenderOutcome | null {
  const result = record(turn);
  const status = record(result?.status)?.tag;
  if (!result || !positive(refreshId) || !positive(owner.paneEpoch) || !Number.isSafeInteger(owner.mount.sequence) ||
      owner.mount.sequence < 1 || owner.mount.type !== "mount") return null;
  let outcome = exact(result.paneRenderOutcome, ["tag", "val"]);
  if (outcome?.tag === "some") outcome = exact(outcome.val, ["tag", "val"]);
  if (!outcome) return null;
  const { tag, val } = outcome;
  if (tag === "pending") return status === "more-work" && matchesRequest(val, owner, refreshId) ? { kind: tag } : null;
  if (status !== "idle" && status !== "checkpoint-ready") return null;
  if (tag === "rejected") return matchesRequest(val, owner, refreshId) ? { kind: tag } : null;
  if (tag !== "refreshed" && tag !== "unchanged") return null;
  const body = exact(val, ["request", "surface", "revision", "patchReceipt"]);
  if (!body || !positive(body.revision, maximumRevision) || !matchesRequest(body.request, owner, refreshId)) return null;
  const surface = exact(body.surface, ["instance", "surface"]);
  const receipt = exact(body.patchReceipt, ["lifetime", "patchSequence"]);
  if (!surface || surface.surface !== owner.mount.windowId || surface.instance !== owner.instanceId || !receipt ||
      !matchesLifetime(receipt.lifetime, owner.lifetime) || !positive(receipt.patchSequence)) return null;
  return { kind: tag === "refreshed" ? "fresh" : "unchanged", lifetime: { ...owner.lifetime }, mount: { ...owner.mount },
    paneEpoch: owner.paneEpoch, surface: owner.mount.windowId, revision: Number(body.revision),
    receipt: Array.from(encodeActorUiPatchReceipt({ lifetime: owner.lifetime, patchSequence: receipt.patchSequence })) };
}
