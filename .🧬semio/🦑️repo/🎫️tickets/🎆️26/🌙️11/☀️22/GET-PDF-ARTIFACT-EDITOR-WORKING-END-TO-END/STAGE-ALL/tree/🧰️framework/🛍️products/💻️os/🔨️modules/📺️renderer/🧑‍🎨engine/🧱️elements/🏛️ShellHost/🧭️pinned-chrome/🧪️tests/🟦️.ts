import { describe, expect, it } from "vitest";
import { chromeProfileNameV1, chromeProfileV1, chromeRegionShownV1, DOCUMENT_ACTIONS_V1, emptyDocumentTextV1, middleSplitNameV1, unsavedEditsV1, untouchedDocumentV1, noteDocumentShownV1, documentShownV1, requestDocumentReplacementV1, pendingDocumentReplacementV1, answerDocumentReplacementV1, documentReplacementTextV1, type DocumentReplacementV1, type ChromeRegionRuleV1 } from "../🟦️.ts";
import { documentHeadlineV1, presentPageTitleV1, subscribePageTitleV1 } from "../../🏷️page-title/🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

describe("pinned chrome", () => {
  it("chooses the profile by composition", () => {
    for (const row of fixture.profiles) expect(chromeProfileNameV1(row.hostMode, row.hubConfigured)).toBe(row.profile);
    expect(chromeProfileV1(false, false).documentBar).toBe(true);
    expect(chromeProfileV1(true, false).documentBar).toBe(false);
  });
  it("shows a region by its rule", () => {
    for (const row of fixture.regions) expect(chromeRegionShownV1(row.rule as ChromeRegionRuleV1, row.active)).toBe(row.shown);
  });
  it("knows the untouched blank document", () => {
    for (const row of fixture.untouched) expect(untouchedDocumentV1(row)).toBe(row.untouched);
  });
  it("remembers which program instance was given a document", () => {
    expect(documentShownV1("p:1")).toBe(false);
    noteDocumentShownV1({ pluginId: "p", instanceId: 1 });
    expect(documentShownV1("p:1")).toBe(true);
    expect(documentShownV1("p:2")).toBe(false);
  });
  it("counts the edits no file holds", () => {
    for (const row of fixture.unsaved) expect(unsavedEditsV1(row.entries as Parameters<typeof unsavedEditsV1>[0], row.savedSeq)).toBe(row.edits);
  });
  it("shortens a long name in the middle without splitting a grapheme", () => {
    for (const row of fixture.names) expect(middleSplitNameV1(row.name)).toEqual({ head: row.head, tail: row.tail });
  });
  it("names the file kind in both languages", () => {
    for (const row of fixture.emptyTexts) expect(emptyDocumentTextV1(row.extension, row.locale)).toBe(row.text);
  });
  it("asks once per replacement and declines a superseded request", async () => {
    for (const row of fixture.replacements) {
      const outcomes = (row.requests as DocumentReplacementV1[]).map(requestDocumentReplacementV1);
      expect(pendingDocumentReplacementV1(), row.name).toEqual(row.requests.at(-1));
      answerDocumentReplacementV1(row.answer);
      expect(await Promise.all(outcomes), row.name).toEqual(row.outcomes);
      expect(pendingDocumentReplacementV1(), row.name).toBeNull();
    }
  });
  it("words the question in both languages and keeps the file name literal", () => {
    for (const row of fixture.replacementTexts) expect(documentReplacementTextV1(row.replacement as DocumentReplacementV1, row.locale)).toEqual({ body: row.body, proceed: row.proceed });
  });
  it("declares mod+o and mod+s", () => {
    expect(DOCUMENT_ACTIONS_V1.map((action) => [action.verb, action.keys])).toEqual([["new", ""], ["open", "mod+o"], ["save", "mod+s"]]);
  });
  it("headlines the opened document, else the page", () => {
    for (const row of fixture.headlines) {
      const page = { title: row.page } as Document;
      let told = 0;
      const stop = subscribePageTitleV1(() => { told += 1; });
      presentPageTitleV1(page);
      if (row.opened !== "") presentPageTitleV1(page, row.opened);
      expect(documentHeadlineV1(page)).toBe(row.headline);
      expect(told).toBeGreaterThan(0);
      stop();
    }
  });
});
