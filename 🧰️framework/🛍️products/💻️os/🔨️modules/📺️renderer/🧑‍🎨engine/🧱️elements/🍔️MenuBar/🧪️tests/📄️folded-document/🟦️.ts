/** 📄️ Where the navbar has no room for the document's name, the compact menu carries it, rename included. */
import { expect, it, vi } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { ShellLanguageSwitchV1 } from "../../../🌐️LanguageSwitch/🟦️.tsx";
import { compactMenuRows } from "../../🟦️.tsx";
import { localDocumentTextV1 } from "../../../🏛️ShellHost/🗂️local-documents/🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

it.each(law.cases)("offers $name in the $locale menu (renamable $renamable)", ({ locale, name, renamable, label }) => {
  const rename = vi.fn();
  const shown = renamable ? localDocumentTextV1("rename", locale, name) : name;
  const rows = compactMenuRows([], locale as "en" | "de", new Map(), new Map(), { label: shown, onSelect: renamable ? rename : undefined });
  const [row] = rows;
  expect(rows.map((entry) => entry.id)).toEqual(["menu-bar.document", "menu-bar.document.separator"]);
  expect(String(row!.label)).toContain(name);
  expect(String(row!.label).toLowerCase()).toContain(label.toLowerCase());
  expect(row!.disabled).toBe(!renamable);
  row!.onSelect?.(new Event("select"));
  expect(rename).toHaveBeenCalledTimes(Number(renamable));
});

it("adds no row where the navbar shows the name", () => {
  expect(compactMenuRows([], "en", new Map(), new Map())).toEqual([]);
});

it.each(["en", "de"] as const)("keeps only the other language in a very narrow %s navbar", (locale) => {
  const markup = renderToStaticMarkup(createElement(ShellLanguageSwitchV1, { locale, mobile: true, locked: false, onChange: () => undefined }));
  const hidden = markup.split("<button").slice(1).map((button) => [/lang="(en|de)"/u.exec(button)![1], button.includes("max-[360px]:hidden")]);
  expect(hidden).toEqual([["en", locale === "en"], ["de", locale === "de"]]);
});
