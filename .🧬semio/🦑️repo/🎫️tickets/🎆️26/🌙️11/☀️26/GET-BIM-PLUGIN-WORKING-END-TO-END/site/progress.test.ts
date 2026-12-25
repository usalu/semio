import { expect, test } from "bun:test";
import cases from "./progress.cases.json";
import texts from "./texts.json";
import { fetchFirst } from "./page-start.js";

for (const row of cases) test(row.name, async () => {
  const values: number[] = [], asked: string[] = [], alerts: string[] = [], breaks = [...row.breaks], all: any[] = [];
  const node = (tag: string): any => { const made = { tag, attributes: {} as Record<string, string>, children: [] as any[], textContent: "", parent: undefined as any,
    setAttribute(name: string, value: string) { this.attributes[name] = value; if (name === "aria-valuenow" && Number(value) > 0 && values.at(-1) !== Number(value)) values.push(Number(value)); }, removeAttribute(name: string) { delete this.attributes[name]; },
    appendChild(child: any) { child.parent = this; this.children.push(child); if (child.attributes.role === "alert") alerts.push(...child.children.filter((part: any) => part.tag === "p").map((part: any) => part.attributes.lang)); },
    addEventListener(_: string, handler: () => void) { queueMicrotask(handler); }, remove() { this.parent.children = this.parent.children.filter((child: any) => child !== this); } }; all.push(made); return made; };
  const body = node("body");
  const fetch = async (path: string) => { asked.push(path); const file = row.files.find((file) => file.path === path)!, torn = breaks.includes(path); if (torn) breaks.splice(breaks.indexOf(path), 1);
    let sent = 0; return { ok: true, status: 200, body: { getReader: () => ({ read: async () => { await Bun.sleep(path === "/core" ? 1 : 8); if (torn) throw new TypeError("network error"); if (sent === file.size) return { done: true }; sent += file.size / (path === "/core" ? 3 : 1); return { done: false, value: { length: file.size / (path === "/core" ? 3 : 1) } }; } }) } }; };
  const window = { document: { body, createElement: node, querySelector: () => true }, location: {}, console: { error() {} }, setTimeout, clearTimeout, AbortController, fetch };
  const leave = await fetchFirst(window as never, texts.page.loading, row.languages, row.kept, row.files);
  const bar = all.find((made) => made.attributes.role === "progressbar")!, panel = body.children[0];
  expect([...asked].sort()).toEqual(row.asked);
  expect(values).toEqual(row.values);
  expect(alerts).toEqual(row.alerts);
  expect(panel.children.some((child: any) => child.attributes.role === "alert")).toBe(false);
  expect(bar.attributes["aria-label"]).toBe(row.languages.map((language) => texts.page.loading.title[language as "en"]).join(" · "));
  if (row.kept) expect(all.filter((made) => made.tag === "p").map((made) => made.textContent)).toContain(row.languages.map((language) => texts.page.loading.starting[language as "en"]).join(" · "));
  if (row.values.length) expect(bar.attributes["aria-valuetext"]).toBeDefined();
  leave!();
  expect(body.children).toEqual([]);
});
