/** 🏷️ The title of every page names the page in the reader's language, for the rows of the feature.
 * @see ./🥒️.feature — the scenarios */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act, fireEvent, screen, waitFor } from "@testing-library/react";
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

it.each([["en", "Autumn colour, 27 October, Zurich"], ["de", "Herbstfärbung, 27. Oktober, Zürich"]] as const)("puts the season of the shown plant first in %s, and no season of another one", (language, season) => {
  const route = parseAddress("#/vegetation/norway-maple").route;
  const t = translator(language);
  const plain = pageTitle(route, manifest, language, t);
  const text = { en: "Autumn colour, 27 October, Zurich", de: "Herbstfärbung, 27. Oktober, Zürich" };
  expect(pageTitle(route, manifest, language, t, { asset: "norway-maple", text })).toBe(`${season} · ${plain}`);
  expect(pageTitle(route, manifest, language, t, { asset: "sunflower", text })).toBe(plain);
});

it("composes the whole title anew after the language changes on a seasoned plant page", async () => {
  location.hash = "#/vegetation/norway-maple?at=zurich&day=300";
  const root = document.createElement("div");
  document.body.replaceChildren(root);
  const unmount = mountArchive(root, { storage: memoryStorage(), languages: ["en"] });
  const entry = manifest.entries.find(({ id }) => id === "norway-maple")!;
  await waitFor(() => expect(document.title).toMatch(new RegExp(`27 October, Zurich.* · ${entry.title.en} · `, "u")), { timeout: 120_000 });
  fireEvent.click(await screen.findByRole("radio", { name: "Deutsch" }));
  await waitFor(() => expect(document.title).toMatch(new RegExp(`27\\. Oktober, Zürich.* · ${entry.title.de} · `, "u")), { timeout: 60_000 });
  for (const english of [entry.title.en, "October", "Architectural Staffage Archive"]) expect(document.title).not.toContain(english);
  fireEvent.click(await screen.findByRole("radio", { name: "English" }));
  await waitFor(() => expect(document.title).toMatch(new RegExp(`27 October, Zurich.* · ${entry.title.en} · `, "u")), { timeout: 60_000 });
  act(() => {
    location.hash = "#/houses";
    dispatchEvent(new HashChangeEvent("hashchange"));
  });
  await waitFor(() => expect(document.title).toBe(pageTitle(parseAddress("#/houses").route, manifest, "en", translator("en"))));
  unmount();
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
