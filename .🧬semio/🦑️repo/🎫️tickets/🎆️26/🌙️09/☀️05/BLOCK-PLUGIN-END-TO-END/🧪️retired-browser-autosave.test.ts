import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./🔣️retired-browser-autosave.json" with { type: "json" };
import * as catalog from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-catalog/🟦️.ts";
import type { PersistenceBinding } from "@semio-tech/framework/backbone";

test("the verified autosave is listed exactly once at its existing browser location", () => {
  const oracle = new Database(":memory:");
  try {
    oracle.exec("CREATE TABLE documents (id TEXT PRIMARY KEY, target TEXT NOT NULL)");
    const add = oracle.query("INSERT OR IGNORE INTO documents VALUES (?, ?)");
    for (const row of fixture) {
      const expected = { documentId: row.documentId, schema: row.schema, name: row.name, surface: row.surface, target: row.expectedPath, storage: "folder" as const, admittedAtMs: row.nowMs };
      oracle.exec("DELETE FROM documents");
      if (row.existing) add.run(row.documentId, "/previous");
      const isOwned = row.binding.kind === "folder" && row.binding.dataClass === "persistedLocalOnly" && row.binding.path === row.expectedPath;
      expect(isOwned && add.run(row.documentId, row.expectedPath).changes === 1).toBe(row.listed);
      const entry = catalog.retiredBrowserAutosaveCatalogEntryV1(row.existing ? [expected] : [], expected, [row.binding as PersistenceBinding]);
      expect(entry).toEqual(row.listed ? expected : null);
      if (entry !== null) expect(catalog.localCatalogBindingV1(entry).path).toBe(row.expectedPath);
    }
  } finally {
    oracle.close();
  }
});

test("retirement lists the autosave after the archive and owner are verified", () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx", "utf8");
  const checked = source.indexOf('new Error("program-retirement.saved-revision-changed")');
  const listing = source.indexOf("retiredBrowserAutosaveCatalogEntryV1(", checked);
  expect(checked).toBeGreaterThan(0);
  expect(listing).toBeGreaterThan(checked);
  expect(source.slice(listing, listing + 1200).includes("recordLocalCatalogRef.current(admitLocalDocument(")).toBe(true);
});
