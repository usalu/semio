import { describe, expect, it } from "vitest";
import { disabledWhileLoadingV1 } from "../🟦️.ts";

const entries = [{ id: "command.importArtifactDocument" }, { id: "window-action.addHandle" }, { id: "panel.inspection" }];
const changes = (entry: { id: string }) => !entry.id.startsWith("panel.");

describe("menu entries while a document loads", () => {
  for (const [locale, reason] of [["en", "Document is still loading"], ["de", "Dokument lädt noch"], ["de-CH", "Dokument lädt noch"], ["fr", "Document is still loading | Dokument lädt noch"]] as const) {
    it(`are disabled with a reason in ${locale} where they would change the document, and only those`, () => {
      expect(disabledWhileLoadingV1(entries, true, changes, locale)).toEqual([{ ...entries[0], disabled: true, reason }, { ...entries[1], disabled: true, reason }, entries[2]]);
    });
  }

  it("are untouched once it is loaded", () => {
    expect(disabledWhileLoadingV1(entries, false, changes, "en")).toBe(entries);
  });
});
