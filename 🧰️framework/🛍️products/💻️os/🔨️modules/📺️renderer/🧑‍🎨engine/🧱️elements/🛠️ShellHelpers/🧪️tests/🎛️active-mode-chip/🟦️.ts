// #region 🧲️Header
/** 🎛️ The navbar names the active mode of a single-mode app (View/Ansicht, Curation/Kuratierung) in every locale and terminology; a mode switcher keeps that job for multi-mode apps. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { describe, expect, it } from "vitest";
import { activeModeChip, EMPTY_APP_LABELS_OVERLAY } from "../../🏷️labels/🟦️.tsx";
// #endregion 🔌️Adapters

//#region 🧱️Fixtures
const label = (en: string, de: string, reuseEn = en, reuseDe = de) => ({ native: { en, de }, reuse: { en: reuseEn, de: reuseDe } });
const view = { id: "view", iconId: "eye", label: label("View", "Ansicht") };
const edit = { id: "edit", iconId: "folder-open", label: label("Curation", "Kuratierung", "Selection", "Auswahl") };
//#endregion 🧱️Fixtures

describe("activeModeChip", () => {
  it("names the one declared mode in English and German with its icon", () => {
    expect(activeModeChip({ modes: [view] }, "view", EMPTY_APP_LABELS_OVERLAY, "native", "en")).toEqual({ id: "view", iconId: "eye", text: "View", ariaLabel: "Active mode: View" });
    expect(activeModeChip({ modes: [view] }, "view", EMPTY_APP_LABELS_OVERLAY, "native", "de")).toEqual({ id: "view", iconId: "eye", text: "Ansicht", ariaLabel: "Aktiver Modus: Ansicht" });
    expect(activeModeChip({ modes: [edit] }, "edit", EMPTY_APP_LABELS_OVERLAY, "native", "de")?.text).toBe("Kuratierung");
  });
  it("follows the terminology and the overlay", () => {
    expect(activeModeChip({ modes: [edit] }, "edit", EMPTY_APP_LABELS_OVERLAY, "reuse", "en")?.text).toBe("Selection");
    const overlay = { ...EMPTY_APP_LABELS_OVERLAY, modeLabels: { edit: "Overlaid" } };
    expect(activeModeChip({ modes: [edit] }, "edit", overlay, "native", "en")?.text).toBe("Overlaid");
  });
  it("falls back to the only mode when the active id is unknown", () => {
    expect(activeModeChip({ modes: [view] }, "", EMPTY_APP_LABELS_OVERLAY, "native", "en")?.id).toBe("view");
  });
  it("stays out of the way of a mode switcher and of apps without modes", () => {
    expect(activeModeChip({ modes: [view, edit] }, "view", EMPTY_APP_LABELS_OVERLAY, "native", "en")).toBeNull();
    expect(activeModeChip({ modes: [] }, "", EMPTY_APP_LABELS_OVERLAY, "native", "en")).toBeNull();
  });
  it("shows available languages for an unsupported locale", () => {
    expect(activeModeChip({ modes: [view] }, "view", EMPTY_APP_LABELS_OVERLAY, "native", "fr")).toEqual({ id: "view", iconId: "eye", text: "View | Ansicht", ariaLabel: "Active mode | Aktiver Modus: View | Ansicht" });
  });
});
