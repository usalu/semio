import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";

const source = readFileSync(new URL("./wfc-browser-scenario.ts", import.meta.url), "utf8");
const match = source.match(/async function activateWindow\(prefix: string\): Promise<boolean> \{([\s\S]*?)\n\}/u);
if (!match) throw Error("activation helper missing");

test.each([["wfc-graph", "wfc-3d-preview"], ["wfc-grid3d-grid", "wfc-grid3d-preview"], ["wfc-grid2d-grid", "wfc-grid2d-preview"]])("selected %s is clicked when %s owns focus", async (target, preview) => {
  const dom = new JSDOM(`<div data-slot="mode-dock-tab" data-window-id="${target}"><button role="tab" aria-selected="true">Graph</button></div><div data-slot="mode-dock-tab" data-window-id="${preview}" data-active="true"><button role="tab" aria-selected="true">Preview</button></div>`);
  const root = dom.window.document;
  let clicks = 0;
  const page = { locator: (selector: string) => ({ count: async () => root.querySelectorAll(selector).length }) };
  const clickUncovered = async (_page: unknown, selector: string) => {
    const button = root.querySelector(selector);
    if (!button) return "absent";
    clicks++;
    root.querySelectorAll(`[data-slot="mode-dock-tab"]`).forEach(tab => tab.removeAttribute("data-active"));
    button.closest(`[data-slot="mode-dock-tab"]`)!.setAttribute("data-active", "true");
    return "ok";
  };
  const waitUntil = async (read: () => Promise<number>, accept: (count: number) => boolean) => { const value = await read(); return { ok: accept(value), value }; };
  const activate = new Function("page", "clickUncovered", "waitUntil", `return async function(prefix) {${match![1]}\n}`)(page, clickUncovered, waitUntil);
  expect(await activate(target)).toBe(true);
  expect(clicks).toBe(1);
  expect(root.querySelector(`[data-window-id="${target}"]`)?.getAttribute("data-active")).toBe("true");
  expect(await activate(target)).toBe(true);
  expect(clicks).toBe(1);
});
