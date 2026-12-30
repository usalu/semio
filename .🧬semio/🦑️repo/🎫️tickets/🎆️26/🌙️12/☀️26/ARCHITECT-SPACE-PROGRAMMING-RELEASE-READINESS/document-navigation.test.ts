import { test, expect } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./document-navigation.json" with { type: "json" };
import { documentNavigationV1 } from "./document-navigation.ts";

for (const row of cases) test("kept document identity: " + row.route, async () => {
  const dom = new JSDOM('<main><section data-semio-browser-documents="saved"><button data-semio-browser-document-action="list"></button></section></main>');
  const document = dom.window.document;
  const section = document.querySelector("section")!;
  const button = section.querySelector("button")!;
  let id = row.old, shown = false;
  function render() {
    document.querySelector("[data-semio-documents]")?.remove();
    section.querySelector("ul")?.remove();
    if (row.route === "catalog") button.setAttribute("aria-haspopup", "dialog");
    else button.setAttribute("aria-expanded", String(shown));
    if (!shown) return;
    if (row.route === "catalog") {
      const dialog = document.createElement("div"); dialog.dataset.semioDocuments = "";
      for (const value of [row.old, row.next]) { const item = document.createElement("button"); item.dataset.documentOpen = value; if (id === value) item.setAttribute("aria-current", "true"); item.onclick = () => { id = value; shown = false; render(); }; dialog.append(item); }
      document.querySelector("main")!.append(dialog);
    } else {
      const ul = document.createElement("ul");
      for (const value of [row.old, row.next]) { const item = document.createElement("li"); item.dataset.semioBrowserDocument = value; if (id === value) item.setAttribute("aria-current", "true"); const open = document.createElement("button"); open.dataset.semioBrowserDocumentAction = "open"; open.onclick = () => { id = value; render(); }; item.append(open); ul.append(item); }
      section.append(ul);
    }
  }
  button.onclick = () => { shown = !shown; render(); }; render();
  class Loc {
    constructor(private get: () => Element | null) {}
    locator(selector: string) { return new Loc(() => this.get()?.querySelector(selector) ?? null); }
    async isVisible() { return this.get() !== null; }
    async getAttribute(name: string) { const el = this.get(); if (!el) throw Error("missing element"); return el.getAttribute(name); }
    async click() { const el = this.get() as HTMLElement | null; if (!el) throw Error("missing click target"); el.click(); }
    async waitFor(options?: {state?: string}) { if ((this.get() !== null) === (options?.state === "hidden")) throw Error("unexpected visibility"); }
  }
  const page = { keyboard: { press: async () => { shown = false; render(); } }, waitForTimeout: async () => {} };
  const nav = documentNavigationV1(page as never, new Loc(() => document.querySelector("main")) as never);
  expect(await nav.active()).toBe(row.old);
  await expect(nav.waitForIdentity(value => value === row.next, 0)).rejects.toThrow("identity did not change");
  id = row.next; render();
  expect(await nav.waitForIdentity(value => value !== row.old, 1000)).toBe(row.next);
  await nav.open(row.old);
  expect(await nav.waitForIdentity(value => value === row.old, 1000)).toBe(row.old);
});
