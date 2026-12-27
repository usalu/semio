import { binary64, binary64Value } from "@semio-tech/framework/value/ieee754";
import { DRAWING_GUIDE_LIMIT, drawingGuideIdValid, drawingGuideValid, type DrawingGuide, type DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { CreateGuide } from "../🦠️mutation/🟦️.ts";

/** 🔺️ One guide entry, or the refusal or no-op code of `create-guide`. */
export function diff(payload: CreateGuide, guides: DrawingGuides): { readonly entries: Readonly<Record<string, DrawingGuide | null>> | null; readonly code: string | null } {
  const id = payload.guideId;
  const current = Object.hasOwn(guides, id) ? guides[id]! : null;
  const guide: DrawingGuide = { axis: payload.axis, position: binary64(payload.position), locked: payload.locked };
  if (!drawingGuideIdValid(id) || !drawingGuideValid(guide)) return { entries: null, code: "mutation.invariant" };
  if (current) return { entries: null, code: current.axis === guide.axis && binary64Value(current.position) === payload.position && current.locked === guide.locked ? "mutation.no-op" : "mutation.duplicate-id" };
  if (Object.keys(guides).length >= DRAWING_GUIDE_LIMIT) return { entries: null, code: "mutation.invariant" };
  return { entries: { [id]: guide }, code: null };
}
