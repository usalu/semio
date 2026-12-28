import { spawnedIdOfWindowInstanceV1, windowProgramGoneV1 } from "../../🪟️spawned-program/🟦️.ts";
import type { PresentValueFormV1, PresentValueSourceV1 } from "../🟦️.ts";

/** 🪟️ A command reads its active document. Each pane reads its own program even in the background. */
export function formSourceResolverV1(primary: PresentValueSourceV1 | null, hosted: ReadonlyMap<string, PresentValueSourceV1 | null>, active?: string) {
  const ids = [...hosted.keys()];
  return (form: PresentValueFormV1): PresentValueSourceV1 | null => {
    if (form.kind === "command") {
      if (form.key.startsWith("os:")) return null;
      return active ? hosted.get(active) ?? null : primary;
    }
    if (!form.windowId || windowProgramGoneV1(form.windowId, ids)) return null;
    const owner = spawnedIdOfWindowInstanceV1(form.windowId, ids);
    return owner === null ? primary : hosted.get(owner) ?? null;
  };
}
