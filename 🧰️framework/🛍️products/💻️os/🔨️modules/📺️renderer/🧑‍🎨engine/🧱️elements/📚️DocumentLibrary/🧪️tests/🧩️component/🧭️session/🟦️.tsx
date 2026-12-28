import { describe, expect, it } from "vitest";
import type { BrowserEntryV1 } from "../../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { browserReferenceBookV1, chooseStartupDocumentV1 } from "../../../🧭️session/🟦️.ts";

const entry = (id: string, changedAt: number, extra: Partial<BrowserEntryV1> = {}): BrowserEntryV1 => ({ id, name: id, schema: "s.draw", createdAt: 0, changedAt, deleted: false, ...extra });

describe("startup decision", () => {
  it("takes the last opened, else the newest, else none, and never a deleted or foreign one", () => {
    const documents = [entry("old", 1), entry("new", 3), entry("gone", 9, { deleted: true }), entry("other", 8, { schema: "s.text" })];
    expect(chooseStartupDocumentV1(documents, "old", "s.draw")?.id).toBe("old");
    expect(chooseStartupDocumentV1(documents, "gone", "s.draw")?.id).toBe("new");
    expect(chooseStartupDocumentV1(documents, null, "s.draw")?.id).toBe("new");
    expect(chooseStartupDocumentV1([entry("gone", 9, { deleted: true })], "gone", "s.draw")).toBeNull();
  });
});

it("remembers the announced image references per document", () => {
  let deliver!: (event: { data: unknown }) => void;
  const book = browserReferenceBookV1({ addEventListener: (_type, listener) => { deliver = listener; } });
  deliver({ data: { document: "a", references: ["h1"] } });
  deliver({ data: { id: "a", revision: 2 } });
  expect([book("a"), book("b")]).toEqual([["h1"], []]);
});
