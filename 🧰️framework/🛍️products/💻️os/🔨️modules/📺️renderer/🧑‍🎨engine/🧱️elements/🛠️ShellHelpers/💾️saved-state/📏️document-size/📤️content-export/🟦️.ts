import { localizedLabelTextV1 } from "../../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

const labels = { en: "Export content", de: "Inhalt exportieren" };

/** 📤️ Offers the active document's content export after its archive reaches the save limit. */
export function documentContentExportV1(locale: string, current: () => boolean, save: () => void) {
  return {
    label: localizedLabelTextV1(labels, locale),
    available: current,
    run() {
      if (current()) save();
    },
  };
}
