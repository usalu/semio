import { binary64Value } from "@semio-tech/framework/value/ieee754";
import type { DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { DeleteGuide } from "../🦠️mutation/🟦️.ts";

/** ↩️ The events that undo `delete-guide`, read from the base state. */
export function inverse(payload: DeleteGuide, guides: DrawingGuides): Readonly<Record<string, unknown>>[] {
  const current = Object.hasOwn(guides, payload.guideId) ? guides[payload.guideId]! : null;
  return current && !current.locked ? [{ mutation: "createGuide", guideId: payload.guideId, ...current, position: binary64Value(current.position) }] : [];
}
