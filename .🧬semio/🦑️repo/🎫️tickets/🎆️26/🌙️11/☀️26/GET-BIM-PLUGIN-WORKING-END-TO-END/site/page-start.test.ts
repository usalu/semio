import { expect, test } from "bun:test";
import cases from "./page-start.cases.json";
import texts from "./texts.json";
import { pageScript } from "./page-start.js";

const source = pageScript("/entry.js").replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
const run = new Function("window", "load", `return (async () => {${new Bun.Transpiler({ loader: "js" }).transformSync(source)}})()`);
const node = (tag: string) => ({ tag, attributes: {} as Record<string, string>, children: [] as any[], textContent: "", click: undefined as undefined | (() => void), parent: undefined as any,
  setAttribute(name: string, value: string) { this.attributes[name] = value; }, appendChild(child: any) { child.parent = this; this.children.push(child); }, prepend(child: any) { child.parent = this; this.children.unshift(child); },
  addEventListener(_: string, handler: () => void) { this.click = handler; }, remove() { this.parent.children = this.parent.children.filter((child: any) => child !== this); } });

for (const row of cases) test(row.name, async () => {
  const marks = new Map<string, string>();
  for (const expected of row.loads) {
    const body = node("body"), seen = { reload: false, app: false };
    const store = { controller: row.worker === "controls" ? {} : null, ready: Promise.resolve(), addEventListener() {}, removeEventListener() {}, register: async () => { if (row.worker === "refused") throw new Error("refused"); } };
    const window = { navigator: { languages: row.languages, serviceWorker: row.worker === "missing" ? undefined : store }, document: { body, createElement: node }, location: { reload: () => void (seen.reload = true) }, console: { error() {} }, setTimeout: (resolve: () => void, delay: number) => { if (delay !== 90000) queueMicrotask(resolve); }, clearTimeout() {}, fetch: async () => ({ status: row.documents }),
      get sessionStorage() { if ((row as { session?: string }).session === "refused") throw new Error("denied"); return { getItem: (key: string) => marks.get(key) ?? null, setItem: (key: string, value: string) => void marks.set(key, value), removeItem: (key: string) => void marks.delete(key) }; } };
    await run(window, async () => void (seen.app = true));
    await Bun.sleep(0);
    expect(seen).toEqual({ reload: expected.reload, app: expected.app });
    const notice = body.children.find((child) => child.attributes.role === "alert"), link = body.children.find((child) => child.tag === "a");
    expect(notice ? notice.children.filter((child: any) => child.tag === "p").map((child: any) => child.attributes.lang).join(" ") : null).toBe(expected.notice);
    expect(link ? link.textContent : null).toBe(expected.link ? texts.page.saved[expected.link as "en" | "de"] : null);
    if (!notice) continue;
    const button = notice.children.find((child: any) => child.tag === "button");
    expect(button.attributes.type).toBe("button");
    button.click();
    expect(body.children).toContain(notice);
    expect(notice.attributes.style).toContain("clip-path");
    expect(notice.children.map((child: any) => child.tag)).not.toContain("button");
  }
});

/** 🗃️ A web storage whose keys are its own properties, as in a browser. */
const storage = (rows: Record<string, string>) => Object.defineProperties({ ...rows } as any, Object.fromEntries(Object.entries({
  getItem(this: any, key: string) { return Object.hasOwn(this, key) ? this[key] : null; }, setItem(this: any, key: string, value: string) { this[key] = String(value); }, removeItem(this: any, key: string) { delete this[key]; },
}).map(([name, value]) => [name, { value, enumerable: false }])));

test("a visit without a store sets the remembered documents aside, and the next one with a store has them back", async () => {
  const config = JSON.stringify({ version: 1, preferences: { "os.config.theme": "dark", "os.config.local-folders": "bindings" } });
  const localStorage = storage({ "semio.os.config": config, "semio.lastDocument.bim": "kept", other: "1" }), sessionStorage = storage({ "semio.site.reloaded": "1", "semio.lastDocument.bim": "kept" });
  const visit = (controlled: boolean) => run({ navigator: { languages: ["en"], serviceWorker: controlled ? { controller: {}, ready: Promise.resolve(), addEventListener() {}, removeEventListener() {}, register: async () => ({}) } : undefined }, document: { body: node("body"), createElement: node }, location: { reload() {} }, console: { error() {} },
    setTimeout: (resolve: () => void, delay: number) => { if (delay !== 90000) queueMicrotask(resolve); }, clearTimeout() {}, fetch: async () => ({ status: 204 }), localStorage, sessionStorage }, async () => {});
  await visit(false);
  expect(["semio.lastDocument.bim" in localStorage, "semio.lastDocument.bim" in sessionStorage, localStorage.other]).toEqual([false, false, "1"]);
  expect(JSON.parse(localStorage["semio.os.config"]).preferences).toEqual({ "os.config.theme": "dark" });
  localStorage["semio.lastDocument.bim"] = "volatile";
  await visit(false);
  await visit(true);
  expect(localStorage["semio.lastDocument.bim"]).toBe("kept");
  expect(JSON.parse(localStorage["semio.os.config"])).toEqual(JSON.parse(config));
  expect("semio.site.remembered" in localStorage).toBe(false);
});
