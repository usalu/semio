import type { DrawingGuide, DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { DeleteGuide } from "../🦠️mutation/🟦️.ts";

/** 🔺️ One guide entry, or the refusal or no-op code of `delete-guide`. */
export function diff(payload: DeleteGuide, guides: DrawingGuides): { readonly entries: Readonly<Record<string, DrawingGuide | null>> | null; readonly code: string | null } {
  const id = payload.guideId;
  const current = Object.hasOwn(guides, id) ? guides[id]! : null;
  if (!current) return { entries: null, code: "mutation.no-op" };
  if (current.locked) return { entries: null, code: "mutation.target-mismatch" };
  return { entries: { [id]: null }, code: null };
}
