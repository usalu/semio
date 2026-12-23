import type { DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { CreateGuide } from "../🦠️mutation/🟦️.ts";

/** ↩️ The events that undo `create-guide`, read from the base state. */
export function inverse(payload: CreateGuide, guides: DrawingGuides): Readonly<Record<string, unknown>>[] {
  return Object.hasOwn(guides, payload.guideId) ? [] : [{ mutation: "deleteGuide", guideId: payload.guideId }];
}
