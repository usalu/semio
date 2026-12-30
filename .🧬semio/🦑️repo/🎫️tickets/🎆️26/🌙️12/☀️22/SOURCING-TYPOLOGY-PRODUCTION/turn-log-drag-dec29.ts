/** 🎚️ Turn log of a slider drag and an immediate Ctrl+Z: when each command is posted, accepted and ended. usage: SOURCING_URL=… LABEL=name bun turn-log-drag-dec29.ts */
import "./journeys/setup.ts";
import { chromium } from "@playwright/test";
import { open } from "./journeys/ui.ts";

const label = process.env.LABEL ?? "cancel";
const browser = await chromium.launch();
const newContext = browser.newContext.bind(browser);
browser.newContext = async (options) => {
  const context = await newContext(options);
await context.addInitScript(() => {
  const log: unknown[] = [];
  (window as unknown as { __turns: unknown[] }).__turns = log;
  const brief = (value: unknown, depth = 0): unknown => {
    if (value instanceof Uint8Array || value instanceof ArrayBuffer) {
      const bytes = value instanceof ArrayBuffer ? new Uint8Array(value) : value;
      return `bytes ${bytes.byteLength} ${new TextDecoder().decode(bytes.subarray(0, 160)).replace(/[^\x20-\x7e]+/g, " ")}`;
    }
    if (typeof value === "string") return value.length > 160 ? `${value.slice(0, 160)}… (${value.length})` : value;
    if (typeof value === "bigint") return `${value}`;
    if (value === null || typeof value !== "object") return value;
    if (depth > 4) return "…";
    if (Array.isArray(value)) return value.length > 6 ? [...value.slice(0, 6).map(entry => brief(entry, depth + 1)), `… ${value.length} entries`] : value.map(entry => brief(entry, depth + 1));
    return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, brief(entry, depth + 1)]));
  };
  const Real = window.Worker;
  window.Worker = class extends Real {
    constructor(script: string | URL, options?: WorkerOptions) {
      super(script, options);
      if (!String(script).includes("shard-worker")) return;
      const post = this.postMessage.bind(this);
      this.postMessage = ((message: any, transfer?: any) => {
        if (message?.requestId) log.push({ t: performance.now(), dir: "ask", id: message.requestId, kind: message.kind, events: brief(message.events), page: message.commandPage ? brief(message.commandPage) : undefined, frame: brief(message.frame), text: message.events?.[0]?.kind === "message" ? new TextDecoder().decode(new Uint8Array(message.events[0].payload.payload)) : undefined, job: message.jobKind, request: brief(message.request) });
        post(message, transfer);
      }) as typeof this.postMessage;
      this.addEventListener("message", event => {
        const data = (event as MessageEvent).data;
        if (data?.kind !== "result" && data?.kind !== "error") return;
        const results = Array.isArray(data.value) ? data.value : [data.value];
        const size = (value: unknown) => { try { return JSON.stringify(value, (_, entry) => (typeof entry === "bigint" ? `${entry}` : entry instanceof Uint8Array ? "b".repeat(entry.byteLength) : entry)).length; } catch { return -1; } };
        log.push({ t: performance.now(), dir: "answer", id: data.requestId, kind: data.kind, timings: data.timings, patches: results.flatMap(result => result?.uiPatches ?? []).map((patch: any) => ({ surface: patch?.surface?.surface, size: size(patch), head: brief(patch) })), effects: brief(results.flatMap(result => result?.effects ?? [])), keys: results[0] && typeof results[0] === "object" ? Object.keys(results[0]) : undefined, error: data.kind === "error" ? brief(data.error ?? data.message) : undefined });
      });
    }
  };
});
  await context.addInitScript(() => {
    (window as unknown as { __trace: string[] }).__trace = [];
  });
  return context;
};
const editor = await open(browser, "en");
const { page } = editor;
await editor.select("wood-slabs-clt-160-5s");
await page.waitForTimeout(Number(process.env.WAIT ?? "0"));
for (const title of await editor.sections()) {
  if ((await editor.node("sourcing-field-length-slider").count()) > 0) break;
  const from = Date.now(), text = () => editor.details().innerText();
  const old = await text();
  await editor.section(title);
  while (Date.now() - from < 12_000 && (await text()) === old) await page.waitForTimeout(40);
  console.log(label, "section", title, Date.now() - from, "ms");
}
const slider = editor.node("sourcing-field-length-slider");
const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!, track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
await page.evaluate(() => { (window as unknown as { __turns: unknown[]; __t0: number }).__turns.splice(0); (window as unknown as { __t0: number }).__t0 = performance.now(); });
await page.mouse.move(thumb.x + thumb.width / 2, thumb.y + thumb.height / 2);
await page.mouse.down();
await page.mouse.move(track.x + track.width * 0.8, thumb.y + thumb.height / 2, { steps: 12 });
await page.waitForTimeout(1200);
const t0 = await page.evaluate(() => (window as unknown as { __t0: number }).__t0);
const now = () => page.evaluate(() => performance.now());
await page.mouse.up();
console.log(label, "released", Math.round((await now()) - t0));
await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
await page.keyboard.press("ControlOrMeta+z");
console.log(label, "undo pressed", Math.round((await now()) - t0));
let last = "";
for (let tick = 0; tick < 160; tick += 1) {
  const value = await editor.value("sourcing-field-length").catch(() => "?");
  if (value !== last) console.log(label, "value", last = value, Math.round((await now()) - t0));
  await page.waitForTimeout(50);
}
const log = await page.evaluate(() => (window as unknown as { __turns: any[] }).__turns);
const answers = new Map(log.filter(entry => entry.dir === "answer").map(entry => [entry.id, entry]));
for (const ask of log) {
  if (ask.dir !== "ask" || !ask.page || [29, 34].includes(ask.page.cursor.kind)) continue;
  const answer = answers.get(ask.id);
  console.log(Math.round(ask.t - t0), ask.page.cursor.kind, "seq", ask.page.cursor.seq, `${ask.page.cursor.pageIndex}/${ask.page.cursor.pageCount}`, (answer?.ingress ?? []).map((entry: any) => entry?.tag).join(), String(ask.page.bytes).slice(8, 110));
}
await (await import("node:fs/promises")).writeFile((await import("node:path")).join(import.meta.dir, "🗑️generated", "boot", `${label}.json`), JSON.stringify({ firstRowMs: 0, log, marks: [] }));
await browser.close();
