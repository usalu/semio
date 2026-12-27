import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";
import { drawingGuideValid, type DrawingGuide, type DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { MoveGuide } from "../🦠️mutation/🟦️.ts";

/** 🔺️ One guide entry, or the refusal or no-op code of `move-guide`. */
export function diff(payload: MoveGuide, guides: DrawingGuides): { readonly entries: Readonly<Record<string, DrawingGuide | null>> | null; readonly code: string | null } {
  const id = payload.guideId;
  const current = Object.hasOwn(guides, id) ? guides[id]! : null;
  if (!current) return { entries: null, code: "mutation.target-missing" };
  if (current.locked) return { entries: null, code: "mutation.target-mismatch" };
  const next: DrawingGuide = { ...current, position: binary64(payload.position) };
  if (!drawingGuideValid(next)) return { entries: null, code: "mutation.invariant" };
  if (payload.position === binary64Value(current.position)) return { entries: null, code: "mutation.no-op" };
  return { entries: { [id]: next }, code: null };
}
