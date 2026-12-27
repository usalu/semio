import { binary64Value } from "@semio-tech/framework/value/ieee754";
import type { DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { MoveGuide } from "../🦠️mutation/🟦️.ts";

/** ↩️ The events that undo `move-guide`, read from the base state. */
export function inverse(payload: MoveGuide, guides: DrawingGuides): Readonly<Record<string, unknown>>[] {
  const current = Object.hasOwn(guides, payload.guideId) ? guides[payload.guideId]! : null;
  return current && !current.locked && binary64Value(current.position) !== payload.position ? [{ mutation: "moveGuide", guideId: payload.guideId, position: binary64Value(current.position) }] : [];
}
