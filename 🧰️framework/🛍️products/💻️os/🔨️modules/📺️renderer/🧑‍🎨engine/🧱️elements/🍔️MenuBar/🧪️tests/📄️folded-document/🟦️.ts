/** 📄️ Where the navbar has no room for the document's name, the compact menu carries it, rename included. */
import { expect, it, vi } from "vitest";
import { createElement, useEffect, useState } from "react";
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { createShellScope, ShellScopeProvider, registerShellActivityRoot } from "@semio-tech/ui-react";
import { createBrowserStoragePort } from "@semio-tech/framework";
import { DatabaseSync } from "node:sqlite";
import owners from "./keyboard-owners.json" with { type: "json" };
import { renderToStaticMarkup } from "react-dom/server";
import { ShellLanguageSwitchV1 } from "../../../🌐️LanguageSwitch/🟦️.tsx";
import { compactMenuRows, ShellMenuBar } from "../../🟦️.tsx";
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

function ScopedMenu({ id, mobile = true }: { id: string; mobile?: boolean }) {
  const [scope] = useState(() => createShellScope({ shellId: id, storage: createBrowserStoragePort(), initialLocale: "en" }));
  useEffect(() => scope.rootRef.current ? registerShellActivityRoot(scope.rootRef.current) : undefined, [scope]);
  return createElement(ShellScopeProvider, { scope, children: createElement("section", { "data-shell-id": id, ref: (node: HTMLElement | null) => { scope.rootRef.current = node; } },
    createElement("button", { type: "button", "data-origin": id }, "Canvas"),
    createElement(ShellMenuBar, { items: [{ id: "file.open", label: "Open", menu: { category: "open" }, onSelect: () => {} }], app: null, locale: "en", terminology: "", mobile }),
    createElement("div", { ref: (node: HTMLDivElement | null) => { scope.portalLayerRef.current = node; } }),
  ) });
}

it("routes the F10 menu shortcut to the shell containing focus", async () => {
  const view = render(createElement("div", null, ...owners.roots.map(id => createElement(ScopedMenu, { key: id, id }))));
  try {
    using sqlite = new DatabaseSync(":memory:");sqlite.exec("create table owners (id text primary key)");
    for (const id of owners.roots) sqlite.prepare("insert into owners values (?)").run(id);
    for (const { id, target } of owners.cases) {
      const origin = view.container.querySelector<HTMLButtonElement>(`[data-origin="${id}"]`)!;origin.focus();fireEvent.keyDown(target === "page" ? document.body : origin, { key: "F10" });
      const expected = sqlite.prepare("select id from owners where id = ?").get(id) as { id: string };
      await waitFor(() => expect(document.activeElement?.closest("[data-shell-id]")?.getAttribute("data-shell-id")).toBe(expected.id));
      expect(document.activeElement?.textContent).toBe("Menu");
    }
  } finally { cleanup(); }
});

it.each(owners.modes)("gives each menu trigger and popup a stable local accessibility relationship: compact=%s", async (mobile) => {
  const views = owners.roots.map(id => render(createElement(ScopedMenu, { id, mobile })));
  try {
    const buttons = views.map(view => view.container.querySelector<HTMLButtonElement>('[aria-haspopup="menu"]')!);
    const ids = buttons.map(button => button.id);
    using sqlite = new DatabaseSync(":memory:");sqlite.exec("create table buttons (id text)");
    for (const id of ids) sqlite.prepare("insert into buttons values (?)").run(id);
    const distinct = sqlite.prepare("select count(distinct id) as count from buttons where id <> ''").get() as { count: number };
    expect(distinct.count).toBe(owners.uniqueTriggers);
    for (let i = 0; i < views.length; i++) views[i]!.rerender(createElement(ScopedMenu, { id: owners.roots[i]!, mobile }));
    expect(buttons.map(button => button.id)).toEqual(ids);
    for (let i = 0; i < buttons.length; i++) {
      fireEvent.click(buttons[i]!);
      await waitFor(() => expect(buttons[i]!.getAttribute("aria-expanded")).toBe("true"));
      const target = buttons[i]!.getAttribute("aria-controls");expect(target).toBeTruthy();
      const menu = document.getElementById(target!);expect(menu?.getAttribute("role")).toBe(owners.relations[i]!.role);
      expect(menu?.closest("[data-shell-id]")?.getAttribute("data-shell-id")).toBe(owners.relations[i]!.root);
    }
    expect(buttons[0]!.getAttribute("aria-controls")).not.toBe(buttons[1]!.getAttribute("aria-controls"));
  } finally { cleanup(); }
});
