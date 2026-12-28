/** 🚫️ A file that is no document is named, with what can be opened and how a picture gets in. */
import { describe, expect, it } from "vitest";
import { documentTransferNoticeTextV1 } from "../../🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json";

describe("an unreadable document file", () => {
  it.each(rows)("$locale", (row) => {
    const text = documentTransferNoticeTextV1("import-unreadable", row.file, row.locale as never);
    for (const part of row.says) expect(text).toContain(part);
  });
});
