/** ⏹️ Stops a running geometry job the way the controls journey does (CLT slab, length 18, Cancel in the Preview) and watches its status. usage: SOURCING_URL=… LABEL=name bun settle-cancel-dec28.ts */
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
        if (message?.requestId) log.push({ t: performance.now(), dir: "ask", stack: (Error.stackTraceLimit = 40, new Error().stack?.split("\n").slice(1).map((line) => line.trim().replace(/https?:\/\/[^\/]+\//, "")).join(" < ")), id: message.requestId, kind: message.kind, events: brief(message.events), page: message.commandPage ? brief(message.commandPage) : undefined, frame: brief(message.frame), text: message.events?.[0]?.kind === "message" ? new TextDecoder().decode(new Uint8Array(message.events[0].payload.payload)) : undefined, job: message.jobKind, request: brief(message.request) });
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
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
    const acks: unknown[] = [];
    (window as any).__acks = acks;
    const tokens = (bytes: ArrayLike<number>, magic: string) => {
      const data = Uint8Array.from(bytes as any);
      if (new TextDecoder().decode(data.subarray(0, magic.length)) !== magic) return null;
      const view = new DataView(data.buffer, magic.length + 1);
      return `${view.getUint32(0, true)}/${view.getBigUint64(4, true)}/${view.getBigUint64(12, true)}/${view.getUint32(20, true)}${magic.endsWith("page.v1") ? ` lane ${view.getUint8(25)}` : ""}`;
    };
    (window as any).__ackTrace = (kind: string, events: any[], result: any, who: string) => {
      const sent = events.map((event) => (event.kind === "message" ? tokens(event.payload.payload, "semio.typed-operation-ack.v1") : null)).filter(Boolean);
      const pages = result.effects.map((effect: any) => (effect.tag === "send-message" && effect.val?.payload?.length !== undefined ? tokens(effect.val.payload, "semio.typed-operation-page.v1") : null)).filter(Boolean);
      if (sent.length || pages.length) acks.push({ t: Math.round(performance.now()), kind, sent, pages, who: pages.length ? who : undefined });
    };
  });
  return context;
};
const editor = await open(browser, "en");
const { page } = editor;
const spoken: string[] = [];
page.on("console", (message) => {
  const text = message.text();
  if (message.type() === "error" || message.type() === "warning" || /more-work streak|silent units|typed-operation slots|typed-operation fault|interactive-job/i.test(text)) spoken.push(`${Math.round(performance.now())} ${text.slice(0, 6000)}`);
});
await editor.select("wood-slabs-clt-160-5s");
await editor.reveal("sourcing-field-length");
const input = await editor.control("sourcing-field-length");
await page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns.splice(0));
await input.fill("18");
await input.press("Enter");
const cancel = editor.preview().locator('[id*="framework.operation."][id$=".cancel"]').first();
const offered = await cancel.waitFor({ state: "visible", timeout: 8_000 }).then(() => true, () => false);
console.log(label, "cancel offered", offered);
const mark = (line: string) => page.evaluate((line) => (window as unknown as { __trace: string[] }).__trace.push(`${Math.round(performance.now())} ${line}`), line);
await mark("CLICK cancel");
if (offered) await cancel.click();
for (let second = 0; second <= 14; second += 1) {
  const node = editor.node("sourcing-preview-geometry");
  const text = (await node.count()) > 0 ? (await node.innerText()).replace(/\s+/g, " ").slice(0, 110) : "(none)";
  const alerts = await page.evaluate(() => [...document.querySelectorAll("[role=alert]")].map((element) => element.textContent?.slice(0, 80)).join(" | "));
  const operation = await page.evaluate(() => [...document.querySelectorAll('[id*="framework.operation."]')].map((element) => (element as HTMLElement).innerText?.replace(/\s+/g, " ").slice(0, 60)).filter(Boolean).slice(0, 3).join(" | "));
  if (second % 2 === 0) console.log(label, "second", second, JSON.stringify(text), JSON.stringify(alerts), "operation", JSON.stringify(operation));
  await page.waitForTimeout(1000);
}
const { writeFile } = await import("node:fs/promises");
await writeFile((await import("node:path")).join(import.meta.dir, "🗑️generated", "boot", `${label}.json`), JSON.stringify({ firstRowMs: 0, log: await page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns), marks: await page.evaluate(() => (window as unknown as { __trace: string[] }).__trace) }));
await writeFile((await import("node:path")).join(import.meta.dir, "🗑️generated", "boot", `${label}.console.txt`), spoken.join("\n"));
console.log(label, "lines", spoken.length, "stalled", spoken.filter((line) => line.includes("silent units")).length);
const trail = (await page.evaluate(() => (window as any).__acks)) as { t: number; kind: string; sent: string[]; pages: string[]; who?: string }[];
const answered = new Set(trail.flatMap((row) => row.sent));
const lost = trail.flatMap((row) => row.pages.filter((name) => !answered.has(name.split(" lane")[0]!)).map((name) => ({ ...row, name })));
console.log(label, "pages", trail.flatMap((row) => row.pages).length, "never acknowledged", lost.length);
for (const row of lost.slice(0, 6)) console.log(label, "LOST", row.t, row.kind, row.name, (row.who ?? "").split("\n").slice(1, 14).map((line) => line.trim().replace(/https?:\/\/[^/]+\/.*\/([^/]+)$/, "$1").replace(/\(https?:[^)]*?:(\d+):\d+\)/, ":$1")).join(" < "));
await writeFile((await import("node:path")).join(import.meta.dir, "🗑️generated", "boot", `${label}.acks.json`), JSON.stringify(trail));
await browser.close();
