import type { DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { SetGuideLocked } from "../🦠️mutation/🟦️.ts";

/** ↩️ The events that undo `set-guide-locked`, read from the base state. */
export function inverse(payload: SetGuideLocked, guides: DrawingGuides): Readonly<Record<string, unknown>>[] {
  const current = Object.hasOwn(guides, payload.guideId) ? guides[payload.guideId]! : null;
  return current && current.locked !== payload.locked ? [{ mutation: "setGuideLocked", guideId: payload.guideId, locked: current.locked }] : [];
}
