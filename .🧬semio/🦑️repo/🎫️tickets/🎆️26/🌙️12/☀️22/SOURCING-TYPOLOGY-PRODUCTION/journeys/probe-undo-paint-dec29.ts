import "./setup.ts";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./ui.ts";
import { showModules } from "./table.ts";

/** ↩️ Ctrl+Z pressed a given time after a length slider drag shows its committed value: at once, after 2 s and after 8 s. */

const SLAB = "wood-slabs-clt-160-5s";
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
      return `bytes ${bytes.byteLength} ${new TextDecoder().decode(bytes.subarray(0, 6000)).replace(/[^\x20-\x7e]+/g, " ")}`;
    }
    if (typeof value === "string") return value.length > 6000 ? `${value.slice(0, 6000)}… (${value.length})` : value;
    if (typeof value === "bigint") return `${value}`;
    if (value === null || typeof value !== "object") return value;
    if (depth > 9) return "…";
    if (Array.isArray(value)) return value.length > 48 ? [...value.slice(0, 48).map(entry => brief(entry, depth + 1)), `… ${value.length} entries`] : value.map(entry => brief(entry, depth + 1));
    return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, brief(entry, depth + 1)]));
  };
  const Real = window.Worker;
  window.Worker = class extends Real {
    constructor(script: string | URL, options?: WorkerOptions) {
      super(script, options);
      if (!String(script).includes("shard-worker")) return;
      const post = this.postMessage.bind(this);
      this.postMessage = ((message: any, transfer?: any) => {
        if (message?.requestId) log.push({ t: performance.now(), dir: "ask", stack: (Error.stackTraceLimit = 40, new Error().stack?.split("\n").slice(1).map((line) => line.trim().replace(/https?:\/\/[^\/]+\//, "")).join(" < ")), id: message.requestId, kind: message.kind, events: brief(message.events), page: message.commandPage ? brief(message.commandPage) : undefined, frame: brief(message.frame), text: message.events?.[0]?.kind === "message" ? new TextDecoder().decode(new Uint8Array(message.events[0].payload.payload)) : undefined, job: message.jobKind, request: brief(message.request) });
        post(message, transfer);
      }) as typeof this.postMessage;
      this.addEventListener("message", event => {
        const data = (event as MessageEvent).data;
        if (data?.kind !== "result" && data?.kind !== "error") return;
        const results = Array.isArray(data.value) ? data.value : [data.value];
        const size = (value: unknown) => { try { return JSON.stringify(value, (_, entry) => (typeof entry === "bigint" ? `${entry}` : entry instanceof Uint8Array ? "b".repeat(entry.byteLength) : entry)).length; } catch { return -1; } };
        log.push({ t: performance.now(), dir: "answer", ingress: brief(results.map((result: any) => result?.commandIngress).filter(Boolean)), id: data.requestId, kind: data.kind, timings: data.timings, patches: results.flatMap(result => result?.uiPatches ?? []).map((patch: any) => ({ surface: patch?.surface?.surface, size: size(patch), head: brief(patch) })), effects: results.flatMap(result => result?.effects ?? []).map((effect: any) => ({ tag: effect?.tag, val: { payload: brief(effect?.val?.payload?.payload ?? effect?.val?.payload) } })), keys: results[0] && typeof results[0] === "object" ? Object.keys(results[0]) : undefined, error: data.kind === "error" ? brief(data.error ?? data.message) : undefined });
      });
    }
  };
});
  return context;
};
for (let round = 0; round < Number(process.env.ROUNDS ?? "12"); round += 1) {
  const wait = 0;
  const editor = await open(browser, "de");
  const { page, settle, eventually } = editor;
  const log = (...parts: unknown[]) => console.log("wait", wait, ...parts);
  const faults: string[] = [];
  page.on("console", message => { if ((message.type() === "error" || message.type() === "warning") && !/preload|404/u.test(message.text())) faults.push(message.text().slice(0, 300)); });
  await editor.select(SLAB);
  await settle(3000);
  await showModules(page);
  await editor.sections();
  const search = editor.pool().getByRole("textbox").first();
  await search.click();
  await search.pressSequentially("ipe");
  await settle(800);
  await search.fill("");
  await settle(800);
  await editor.select(SLAB);
  await editor.section("Geometrie 1/2");
  const slider = editor.node("sourcing-field-length-slider");
  const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!;
  const track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
  const before = await editor.dimensions(SLAB);
  const y = thumb.y + thumb.height / 2;
  await page.mouse.move(thumb.x + thumb.width / 2, y);
  await page.mouse.down();
  await page.mouse.move(track.x + track.width * 0.8, y, { steps: 12 });
  await eventually(async () => { if (await editor.dimensions(SLAB) === before) throw new Error("no preview"); }, 30_000).catch(error => log(String(error).slice(0, 80)));
  await page.mouse.up();
  await eventually(async () => { if (await editor.readout("sourcing-field-length") !== await editor.value("sourcing-field-length")) throw new Error("unsettled"); }, 30_000);
  await settle(wait);
  log("after drag", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press("ControlOrMeta+z");
  await settle(6000);
  log("after undo", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  if (await editor.value("sourcing-field-length") !== "6") {
    const turns = await page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns.slice(-5000));
    const painted = await page.evaluate(() => [...document.querySelectorAll("[id*='sourcing-field-length'], [role=row]")].slice(0, 12).map(element => (element as HTMLElement).innerText.replace(/\s+/gu, " ").slice(0, 160)));
    writeFileSync(join(process.env.OUT!, `stale-${round}.json`), JSON.stringify({ painted, turns }));
    console.log("STALE", round);
    await editor.context.close();
    break;
  }
  await page.locator("[id='framework.panel.history']").click();
  await settle(1500);
  log("history", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[id^='panel:framework.panel.history/'][role=treeitem]")].map(element => (element as HTMLElement).innerText.replace(/\s+/gu, " ").trim()).filter(Boolean))));
  log("with History open", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  if (await editor.value("sourcing-field-length") !== "6") {
    await editor.select("wood-slabs-box-254");
    await editor.select(SLAB);
    await settle(3000);
    log("REPAINTED by another selection", await editor.value("sourcing-field-length"), await editor.dimensions(SLAB));
  }
  log("faults", JSON.stringify(faults.slice(-6)));
  await editor.context.close();
}
await browser.close();
