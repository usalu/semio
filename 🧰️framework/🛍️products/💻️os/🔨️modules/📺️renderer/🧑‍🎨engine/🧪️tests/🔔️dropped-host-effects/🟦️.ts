/** 🔔️ An effect pass discarded by the owner check is reported through the notice channel in en and de, never silently. */
import { describe, expect, it } from "vitest";
import vocabulary from "../../🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🔣️.json";
import { DROPPED_HOST_EFFECTS_CODE_V1, droppedHostEffectsNoticeTextV1, reportDroppedHostEffectsV1 } from "../../🧱️elements/🏛️ShellHost/📣️dropped-host-effects/🟦️.ts";

describe("dropped host effects", () => {
  it("reports a discarded utility switch with its code in en and de", () => {
    const seen: Array<readonly [string, string, string]> = [];
    const effects = [{ setActiveUtility: { windowId: "process-workpiece", utilityId: "select" } }];
    expect(reportDroppedHostEffectsV1(effects, "en", (text, kind, code) => seen.push([text, kind, code]))).toBe(true);
    expect(reportDroppedHostEffectsV1(effects, "de-DE", (text, kind, code) => seen.push([text, kind, code]))).toBe(true);
    expect(seen).toEqual([[vocabulary.text.en, "warning", DROPPED_HOST_EFFECTS_CODE_V1], [vocabulary.text.de, "warning", DROPPED_HOST_EFFECTS_CODE_V1]]);
    expect(droppedHostEffectsNoticeTextV1("fr")).toBe(`${vocabulary.text.en} | ${vocabulary.text.de}`);
  });

  it("reports nothing for a pass without effects", () => {
    expect(reportDroppedHostEffectsV1([], "en", () => { throw new Error("must not notify"); })).toBe(false);
  });
});
