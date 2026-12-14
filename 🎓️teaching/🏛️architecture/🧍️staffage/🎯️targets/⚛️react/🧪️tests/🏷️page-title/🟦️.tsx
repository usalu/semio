/** 🏷️ The title of every page names the page in the reader's language, for the rows of the feature.
 * @see ./🥒️.feature — the scenarios */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act, waitFor } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Language, Manifest } from "@teaching/staffage";
import { mountArchive } from "@teaching/staffage-react/app";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { parseAddress } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { pageTitle } from "../../🔨️modules/🗺️routing/🏷️title/🟦️.ts";

const manifest = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🔣️.json"), "utf8")) as Manifest;
const rows = readFileSync(resolve(import.meta.dirname, "🥒️.feature"), "utf8")
  .split("\n")
  .filter((line) => /^\s*\| #/u.test(line))
  .map((line) => line.split("|").slice(1, -1).map((cell) => cell.trim()) as [string, Language, string]);

it.each(rows)("%s in %s", (address, language, title) => {
  expect(pageTitle(parseAddress(address).route, manifest, language, translator(language))).toBe(title);
});

it("keeps the kind of page while the catalog is not loaded", () => {
  expect(pageTitle(parseAddress("#/houses/street-court-house").route, null, "en", translator("en"))).toBe("Asset · Architectural Staffage Archive");
});

it("follows the address of the mounted archive", async () => {
  location.hash = "#/houses";
  const root = document.createElement("div");
  document.body.append(root);
  mountArchive(root, { storage: memoryStorage(), languages: ["en"], catalog: { manifest: async () => manifest, category: async () => null } });
  await waitFor(() => expect(document.title).toBe(rows[1]![2]));
  act(() => {
    location.hash = "#/houses/street-court-house";
    dispatchEvent(new HashChangeEvent("hashchange"));
  });
  await waitFor(() => expect(document.title).toBe(rows[3]![2]));
});
