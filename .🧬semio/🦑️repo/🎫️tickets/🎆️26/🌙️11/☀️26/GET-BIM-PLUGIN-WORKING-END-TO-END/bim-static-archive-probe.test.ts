import { expect, test } from "bun:test";
import fixture from "./bim-static-archive-probe.json" with { type: "json" };
import { staticAutosaveDocumentV1 } from "./bim-static-archive-probe.mjs";

test("static BIM autosave routes round-trip exact persisted keys", () => {
  for (const row of fixture) {
    const observed = staticAutosaveDocumentV1("http://127.0.0.1:6302", row.key);
    if (!row.id) {
      expect(observed).toBeUndefined();
      continue;
    }
    const [identifier, url] = observed!;
    expect(identifier).toBe(row.id);
    const parsed = new URL(url);
    expect(parsed.pathname).toBe("/semio-backbone");
    expect([parsed.searchParams.get("uri"), parsed.searchParams.get("documentId")].join("\n")).toBe(row.key);
  }
});
