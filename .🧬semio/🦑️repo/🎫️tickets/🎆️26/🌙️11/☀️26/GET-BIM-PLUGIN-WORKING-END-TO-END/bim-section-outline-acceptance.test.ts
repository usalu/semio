import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { Database } from "bun:sqlite";
import pointerCases from "./bim-section-pointer-guard.cases.json";
import { CHECKS } from "./bim-acceptance-gaps.ts";
import { expectedGapChecksV1 } from "./bim-acceptance-runner.mjs";
import { sectionOutlineAcceptanceV1, watchSectionPointerV1 } from "./bim-section-outline-acceptance.ts";

test("Section outline is required in both mounted languages", async () => {
 const check = CHECKS.find(row => row.id === "section-outline-keyboard");
 expect(check?.group).toBe("gaps-views"); expect(check?.german).toBe(true);
 const ids = (await expectedGapChecksV1("gaps-views")).map((row: { check: string }) => row.check);
 expect(ids).toContain("section-outline-keyboard"); expect(ids).toContain("section-outline-keyboard-de");
});

test("a missing Section outline fails rather than passing", async () => {
 const trigger = { waitFor: async () => { throw Error("Section outline missing"); } };
 const driver = { language: "en", download: async (_name: string, action: () => Promise<void>) => { await action(); return Buffer.from(JSON.stringify({walls: {wall: {}}, columns: {column: {}}})); }, action: async () => {}, show: async () => {}, surface: () => ({ getByRole: () => trigger }) };
 await expect(sectionOutlineAcceptanceV1(driver as never)).rejects.toThrow("Section outline missing");
});

const evaluateDrawingFocus = (focus: () => string) => async (check: (node: unknown) => unknown) => {
 const node = { hasAttribute: (name: string) => name === "data-drawing-surface", ownerDocument: { activeElement: null as unknown } };
 node.ownerDocument.activeElement = focus() === "drawing" ? node : {};
 return check(node);
};

for (const language of ["en", "de"] as const) test(`Section mixed keyboard path dispatches selection in ${language}`, async () => {
 let focus = "", active = 0; const selected = [false, false], keys: string[] = [];
 const rows = [{id: "wall"}, {id: "column"}];
 const options = {
  evaluateAll: async (run: (elements: unknown[]) => unknown) => run(rows.map(row => ({getAttribute: (name: string) => name === "data-outline-target" ? row.id : null}))),
  nth: (i: number) => ({getAttribute: async (name: string) => name === "id" ? `option-${i}` : name === "aria-selected" ? String(selected[i]) : null}),
  first: () => ({getAttribute: async (name: string) => name === "aria-setsize" ? "2" : null}),
 };
 const list = {waitFor: async () => {}, evaluate: async (run: (node: unknown) => unknown) => {const node = {ownerDocument: {activeElement: focus === "list" ? null as unknown : {}}}; if (focus === "list") node.ownerDocument.activeElement = node; return run(node);}, getByRole: () => options, getAttribute: async () => `option-${active}`};
 const trigger = {waitFor: async () => {}, focus: async () => {focus = "trigger";}};
 const driver = {language, download: async (_name: string, action: () => Promise<void>) => {await action(); return Buffer.from(JSON.stringify({walls: {wall: {}}, columns: {column: {}}}));}, action: async () => {}, show: async () => {}, surface: () => ({evaluate: evaluateDrawingFocus(() => focus), getByRole: (role: string, query: {name: string}) => {expect(query.name).toBe(language === "de" ? "Schnitt" : "Section"); return role === "button" ? trigger : list;}}), settle: async () => {}, press: async (key: string) => {keys.push(key); if (focus === "trigger" && key === "Enter") focus = "list"; else if (key === "Home") active = 0; else if (key === "ArrowDown") active++; else if (key === "Space") selected[active] = !selected[active]; else if (key === "Enter") {selected[0] = active === 0; selected[1] = active === 1; focus = "drawing";}}};
 await sectionOutlineAcceptanceV1(driver as never);
 expect(keys).toEqual(["Enter", "Home", "Enter", "Enter", "Home", "ArrowDown", "Space", "Enter"]);
 expect(selected).toEqual([false, true]); expect(focus).toBe("drawing");
});

for (const touched of [false, true]) test(`Section pointer guard observes and removes listeners: ${touched}`, async () => {
  const listeners = new Map<string, (event: unknown) => void>();
  const previous = { window: globalThis.window, document: globalThis.document, Element: globalThis.Element };
  class ElementStub { constructor(private id: string) {} matches(_selector: string) { return this.id === "window:bim-edit-section"; } }
  Object.assign(globalThis, { window: {}, Element: ElementStub, document: { addEventListener: (type: string, fn: (event: unknown) => void) => listeners.set(type, fn), removeEventListener: (type: string, fn: (event: unknown) => void) => { if (listeners.get(type) === fn) listeners.delete(type); } } });
  try {
    const page = { evaluate: async (fn: (value: string) => unknown, value: string) => fn(value) };
    const release = await watchSectionPointerV1(page as never);
    listeners.get("pointermove")!({composedPath: () => [new ElementStub(touched ? "window:bim-edit-section" : "window:bim-edit-plan")]});
    if (touched) await expect(release()).rejects.toThrow("Section received pointer input");
    else await release();
    expect(listeners.size).toBe(0);
  } finally { Object.assign(globalThis, previous); }
});

for (const language of ["en", "de"] as const) test(`simulated 70-row mixed Section pages preserve selection in ${language}`, async () => {
  const { Database } = await import("bun:sqlite");
  const { mixedOutlineAcceptanceV1 } = await import("./bim-plan-outline-acceptance.ts");
  const ids = Array.from({length: 70}, (_, i) => `element-${String(i).padStart(2, "0")}`);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE outline (position INTEGER, id TEXT, kind TEXT)");
    ids.forEach((id, i) => db.run("INSERT INTO outline VALUES (?, ?, ?)", [i, id, i % 2 ? "column" : "wall"]));
    const oracle = db.query("SELECT id FROM outline ORDER BY position LIMIT 64 OFFSET 64").all() as {id: string}[];
    expect(oracle.map(row => row.id)).toEqual(ids.slice(64));
    let focus = "", active = 0, offset = 0, paging = false; const selection = new Set<string>(), pages: number[] = [];
    const pageRows = () => ids.slice(offset, offset + 64);
    const options = {
      evaluateAll: async (run: (elements: unknown[]) => unknown) => run(pageRows().map(id => ({getAttribute: (name: string) => name === "data-outline-target" ? id : null}))),
      nth: (i: number) => ({ getAttribute: async (name: string) => name === "id" ? `option-${pageRows()[i]}` : name === "aria-selected" ? String(selection.has(pageRows()[i]!)) : null }),
      first: () => ({ getAttribute: async (name: string) => name === "aria-setsize" ? "70" : name === "aria-posinset" ? String(offset + 1) : null }),
    };
    const list = {waitFor: async () => {}, getByRole: () => options, getAttribute: async (name:string) => name === "aria-busy" ? (paging ? "true" : null) : `option-${pageRows()[active]}`, evaluate: async (run: (node: unknown) => unknown) => {const node = {ownerDocument: {activeElement: focus === "list" ? null as unknown : {}}}; if (focus === "list") node.ownerDocument.activeElement = node; return run(node);}};
    const trigger = {waitFor: async () => {}, focus: async () => {focus = "trigger";}};
    const driver = { language, show: async () => {}, settle: async () => { paging = false; }, surface: () => ({evaluate: evaluateDrawingFocus(() => focus), getByRole: (role: string, query: {name: string}) => {expect(query.name).toBe(language === "de" ? "Schnitt" : "Section"); return role === "button" ? trigger : list;}}), press: async (key: string) => {
      if (focus === "trigger" && key === "Enter") focus = "list";
      else if (key === "Home") active = 0;
      else if (key === "ArrowDown") active++;
      else if (key === "Space") {const id = pageRows()[active]!; if (selection.has(id)) selection.delete(id); else selection.add(id);}
      else if (key === "Enter") {selection.clear(); selection.add(pageRows()[active]!); focus = "drawing";}
      else if (key === "PageDown") {paging = true; offset = 64; active = 0; pages.push(offset); expect(pageRows()).toEqual(oracle.map(row => row.id));}
      else if (key === "PageUp") {if (paging) throw Error("PageUp dispatched before the previous page settled"); paging = true; offset = 0; active = 0; pages.push(offset);}
    }};
    await mixedOutlineAcceptanceV1(driver as never, "section", language === "de" ? "Schnitt" : "Section", ids.filter((_, i) => i % 2 === 0), ids.filter((_, i) => i % 2 === 1));
    expect(pages).toEqual([64, 0]); expect([...selection]).toEqual([ids[1]!]);
  } finally { db.close(); }
});

test("Section pointer guard recognizes direct and instance-addressed surfaces", async () => {
 const previous = { window: globalThis.window, document: globalThis.document, Element: globalThis.Element };
 using db = new Database(":memory:");
 const oracle = db.query("select (?1 = ?2 or (substr(?1,1,7) = 'window:' and substr(?1,-length(?3)) = ?3)) as touched");
 try {
  for (const row of pointerCases) {
   const dom = new JSDOM("<!doctype html><section><span></span></section>");
   Object.assign(globalThis, { window: dom.window, document: dom.window.document, Element: dom.window.Element });
   const surface = dom.window.document.querySelector("section")!;
   surface.setAttribute("data-surface-id", row.id);
   const independent = oracle.get(row.id, "window:bim-edit-section", '"bim-edit-section"]') as { touched:number };
   expect(Boolean(independent.touched)).toBe(row.touched);
   const page = { evaluate: async (fn: (value: any) => unknown, value: any) => fn(value) };
   const release = await watchSectionPointerV1(page as never);
   surface.querySelector("span")!.dispatchEvent(new dom.window.Event("pointermove", { bubbles:true, composed:true }));
   if (row.touched) await expect(release()).rejects.toThrow("Section received pointer input");
   else await release();
   dom.window.close();
  }
 } finally { Object.assign(globalThis, previous); }
});
