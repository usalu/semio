// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/dropped-host-effects/component.ts
/** 🔔️ Makes an effect pass that the owner check discards observable. */
// #endregion 🧲️Header

import vocabulary from "./🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";

export const DROPPED_HOST_EFFECTS_CODE_V1: string = vocabulary.code;

/** 🗣️ The notice text in `locale`. */
export function droppedHostEffectsNoticeTextV1(locale: string): string {
  return localizedLabelTextV1(vocabulary.text, locale);
}

/** 🧾️ Reports the discarded effects through the shell notice channel; a pass with no effect reports nothing. */
export function reportDroppedHostEffectsV1(effects: readonly unknown[], locale: string, notice: (text: string, kind: "warning", code: string) => void): boolean {
  if (effects.length === 0) return false;
  notice(droppedHostEffectsNoticeTextV1(locale), "warning", DROPPED_HOST_EFFECTS_CODE_V1);
  return true;
}
