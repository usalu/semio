import { describe, expect, it } from "vitest";
import cases from "./🧫️cases.json" with { type: "json" };
import { browserDocumentSizeTextV1, browserListedDocumentsV1 } from "../../🟦️.ts";

describe("saved document listing", () => {
  it("lists what holds something or was named, with its size", () => {
    expect(browserListedDocumentsV1(cases.documents)).toEqual(cases.documents.filter((document) => document.listed));
    for (const row of cases.documents) {
      expect(browserDocumentSizeTextV1(row.bytes, "en").replace(/\s/gu, " ")).toBe(row.en);
      expect(browserDocumentSizeTextV1(row.bytes, "de").replace(/\s/gu, " ")).toBe(row.de);
    }
  });
});
