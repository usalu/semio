/** 🧪️ Times of an example switch, step by step, from what the page does: worker traffic, IndexedDB writes, the switch cover, the drawn scene and the header's save state. Changes nothing.
 * Run: `node 🧪️switch-times.ts <base URL> block3d|block5d plain|edited` */
import { chromium } from "playwright";
import { execSync } from "node:child_process";

const [base, route, mode] = [process.argv[2]!, process.argv[3]!, process.argv[4]!];
const browser = await chromium.launch({ channel: "chrome" });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
await page.addInitScript(() => {
  const events: [number, string][] = [];
  const note = (text: string) => events.push([performance.now(), text]);
  Object.assign(window, { __times: events, __note: note });
  const words = ["localDocumentArchiveCapture", "documentArchiveHeld", "documentArchiveReplaced", "localDocumentArchive", "document-archive-application-receipt", "close", "open"];
  const Native = window.Worker;
  const describe = (direction: string, data: unknown) => {
    const wire = (data as { wire?: Uint8Array })?.wire;
    if (!wire) return;
    const text = new TextDecoder().decode(wire.subarray(0, 400)), word = words.find(candidate => text.includes(candidate));
    if (word && (word !== "open" || text.includes("clientInstanceId"))) note(`worker ${direction} ${word}`);
  };
  window.Worker = class extends Native {
    constructor(url: string | URL, options?: WorkerOptions) { super(url, options); this.addEventListener("message", event => describe("<-", event.data)); }
    postMessage(message: any, ...rest: any[]) { describe("->", message); return (Native.prototype.postMessage as any).call(this, message, ...rest); }
  } as any;
  const put = IDBObjectStore.prototype.put;
  IDBObjectStore.prototype.put = function (this: IDBObjectStore, value: any, key?: IDBValidKey) {
    if (this.name === "heads") note(`store heads revision ${value?.revision} bytes ${value?.bytes} entry ${String((key as string[])?.[0]).slice(0, 4)}`);
    if (this.name === "catalogue") note(`store catalogue ${value?.name || "''"} ${String(value?.id).slice(0, 4)}`);
    return put.call(this, value, key);
  };
  const seen = new Map<string, string>();
  const look = () => {
    const world = document.querySelector('[data-surface-id$="-world"]')?.getAttribute("data-instances-json") ?? "";
    for (const [what, value] of [["scene", String(world.length)], ["header", document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state") ?? "none"], ["cover", document.querySelector("[data-semio-document-switch]") ? "shown" : "gone"]] as const) {
      if (seen.get(what) !== value) { seen.set(what, value); note(`${what} ${value}`); }
    }
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
});
page.on("console", message => { if (/load\.not-calm|\[os-shell\]/u.test(message.text())) void page.evaluate(text => (window as any).__note(`console ${text}`), message.text().slice(0, 110)).catch(() => {}); });
await page.goto(new URL(`${route}/`, base).href);
await page.waitForSelector("[data-semio-os-ready]", { timeout: 120_000, state: "attached" });
await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 60_000 }).catch(() => {});
await page.waitForTimeout(4000);
if (mode === "edited") {
  await page.getByRole("menuitem", { name: "Actions", exact: true }).click();
  await page.getByRole("menuitem", { name: route === "block3d" ? /Add Vortex$/u : /Add Grip$/u }).first().click();
  await page.waitForTimeout(3000);
}
await page.getByRole("combobox", { name: "Example" }).click();
await page.getByRole("option", { name: "Nakagin Capsule", exact: true }).click();
let zero = await page.evaluate(() => performance.now());
const question = page.getByRole("button", { name: "Continue without saving" });
if (await question.waitFor({ state: "visible", timeout: 2500 }).then(() => true, () => false)) { await question.click(); zero = await page.evaluate(() => performance.now()); }
await page.waitForTimeout(15_000);
const events = await page.evaluate(() => (window as any).__times as [number, string][]);
console.log(`load: ${execSync("uptime").toString().replace(/.*load averages?: /u, "").trim()}`);
for (const [at, text] of events) if (at >= zero - 5) console.log(`${String(Math.round(at - zero)).padStart(6)} ms  ${text}`);
await browser.close();
