import type { DrawingGuide, DrawingGuides } from "../../../../../✳️any/🧬️schema/📏️guide/🟦️.ts";
import type { SetGuideLocked } from "../🦠️mutation/🟦️.ts";

/** 🔺️ One guide entry, or the refusal or no-op code of `set-guide-locked`. */
export function diff(payload: SetGuideLocked, guides: DrawingGuides): { readonly entries: Readonly<Record<string, DrawingGuide | null>> | null; readonly code: string | null } {
  const id = payload.guideId;
  const current = Object.hasOwn(guides, id) ? guides[id]! : null;
  if (!current) return { entries: null, code: "mutation.target-missing" };
  if (current.locked === payload.locked) return { entries: null, code: "mutation.no-op" };
  return { entries: { [id]: { ...current, locked: payload.locked } }, code: null };
}
