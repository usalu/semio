/** 🔁️ The same turn log for a reload of a changed document (one deletion from stock), `REPEAT` reloads with their first-row times; the log of the last one is written. One first visit that writes the shard worker's turn log: what each request carried, the guest time of its reply, the drive polls and the patched surfaces, plus the worker's CPU samples. usage: SOURCING_URL=… LABEL=name bun turn-log-boot-dec27.ts */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const label = process.env.LABEL ?? "turns";
process.argv.splice(2);
process.chdir(join(import.meta.dir, "../../../../../../.."));
const out = join(import.meta.dir, "🗑️generated", "boot");
process.env.JOURNEY_ARTIFACTS = join(out, "kit");
const { chromium, url } = await import("../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts");
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1280, height: 800 } });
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
  const marks: { t: number; what: string; ms?: number }[] = [];
  (window as unknown as { __marks: unknown }).__marks = marks;
  new PerformanceObserver(list => { for (const entry of list.getEntries()) marks.push({ t: entry.startTime, what: "longtask", ms: entry.duration }); }).observe({ type: "longtask", buffered: true });
  const seen = new Set<string>();
  let shown = "";
  const look = () => {
    const now = document.body ? `${document.body.querySelectorAll("*").length} ${[...document.body.querySelectorAll("[role=status],[role=progressbar],[aria-busy=true],[role=dialog]")].map(element => `${element.getAttribute("role")}:${(element.textContent ?? "").slice(0, 60)}`).join(" | ")} :: ${document.body.innerText.replace(/\s+/g, " ").slice(0, 200)}` : "";
    if (now !== shown) marks.push({ t: performance.now(), what: `dom ${(shown = now)}` });
    if (performance.now() < 15_000) setTimeout(look, 100);
  };
  setTimeout(look, 100);
  new MutationObserver(() => {
    for (const [what, selector] of [["row", "tbody tr[data-row-id]"], ["table", "table"], ["window", "[data-window-id]"]] as const) if (!seen.has(what) && document.querySelector(selector)) { seen.add(what); marks.push({ t: performance.now(), what }); }
  }).observe(document, { childList: true, subtree: true });
});
const page = await context.newPage();
const tracePath = join(out, `${label}-trace.json`);
if (process.env.TRACE === "1") await browser.startTracing(page, { path: tracePath, categories: ["devtools.timeline", "v8", "toplevel", "disabled-by-default-v8.cpu_profiler"] });
const profiler = process.env.PROFILE === "1" ? await context.newCDPSession(page) : undefined;
if (profiler) { await profiler.send("Profiler.enable"); await profiler.send("Profiler.setSamplingInterval", { interval: 500 }); await profiler.send("Profiler.start"); }
const rows = () => page.locator("tbody tr[data-row-id]").first().waitFor({ state: "visible", timeout: 90_000 });
await page.goto(url, { waitUntil: "commit" });
await rows();
await page.waitForTimeout(9000);
await page.getByRole("button", { name: /^(Skip|Überspringen)/u }).first().click({ timeout: 1500 }).catch(() => undefined);
await page.getByRole("button", { name: /^(More for|Mehr zu) /u }).first().click();
await page.getByRole("menuitem", { name: /Delete from stock|Aus dem Bestand/u }).click();
await page.waitForFunction(() => /\b29 (of|von) 29\b/u.test(document.body.innerText), undefined, { timeout: 60_000 });
await page.waitForTimeout(5000);
const times: number[] = [];
for (let visit = 0; visit < Number(process.env.REPEAT ?? "5"); visit++) {
  const started = Date.now();
  await page.goto(url, { waitUntil: "commit" });
  await rows();
  times.push(Date.now() - started);
  await page.waitForTimeout(2000);
  await writeFile(join(out, `${label}-${visit}.json`), JSON.stringify({ firstRowMs: times.at(-1), log: await page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns), marks: await page.evaluate(() => (window as unknown as { __marks: unknown[] }).__marks) }));
  if (visit + 1 < Number(process.env.REPEAT ?? "5")) await page.waitForTimeout(7000);
}
const firstRowMs = times.at(-1)!;
console.log("reload first rows", JSON.stringify(times));
await page.waitForTimeout(Number(process.env.HOLD ?? "4") * 1000);
const log = await page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns);
const marks = await page.evaluate(() => (window as unknown as { __marks: unknown[] }).__marks);
if (process.env.TRACE === "1") await browser.stopTracing();
if (profiler) await writeFile(join(out, `${label}-main.cpuprofile`), JSON.stringify((await profiler.send("Profiler.stop")).profile));
await writeFile(join(out, `${label}.json`), JSON.stringify({ firstRowMs, log, marks }, null, 1));
console.log("first row", firstRowMs, "entries", log.length);
await browser.close();
