/** 🔬️ Why an opened panel does not show: the messages between page and guest worker, the hop measures of every refresh and drain, and whether an unrelated
 * selection change brings the panel up. Usage: `bun probe-panel-wake.ts` */
import { join } from "node:path";
import { inBrowser, type Seat } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

function spy(): void {
  const log: { at: number; way: string; text: string }[] = [];
  (window as unknown as { __wire: typeof log }).__wire = log;
  const shape = (data: unknown): string => {
    const found: string[] = [];
    const walk = (value: unknown, depth: number) => {
      if (!value || typeof value !== "object" || ArrayBuffer.isView(value) || depth > 6 || found.length > 24) return;
      for (const [key, item] of Object.entries(value)) {
        if (/^(kind|type|tag|status|bodyKey|surface|reason|driveStopped)$/u.test(key) && typeof item === "string" && item.length < 60) found.push(key === "kind" || key === "tag" || key === "type" ? item : `${key}=${item}`);
        if (key === "uiPatches" && Array.isArray(item) && item.length) found.push(`patches=${item.length}`);
        if (key === "effects" && Array.isArray(item) && item.length) found.push(`effects=${item.length}`);
        if (key === "nextWake" && item !== null && item !== undefined) found.push(`wake=${String(item)}`);
        walk(item, depth + 1);
      }
    };
    walk(data, 0);
    const named = new Set<string>();
    const search = (value: unknown, depth: number) => {
      if (depth > 6 || value === null || value === undefined) return;
      const text = typeof value === "string" ? value : value instanceof Uint8Array && value.byteLength < 65_536 ? new TextDecoder().decode(value) : Array.isArray(value) && value.length < 65_536 && typeof value[0] === "number" ? new TextDecoder().decode(Uint8Array.from(value as number[])) : null;
      if (text !== null) { for (const match of text.matchAll(/filter-(?:apply|check|open)/gu)) named.add(`names=${match[0]}`); return; }
      if (typeof value === "object" && !ArrayBuffer.isView(value)) for (const item of Object.values(value)) search(item, depth + 1);
    };
    search(data, 0);
    return [...new Set(found), ...named].join(",");
  };
  const native = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (this: Worker & { __heard?: boolean }, ...args: unknown[]) {
    if (!this.__heard) {
      this.__heard = true;
      this.addEventListener("message", (event) => log.push({ at: performance.now(), way: "from", text: shape(event.data) }));
    }
    log.push({ at: performance.now(), way: "to", text: shape(args[0]) });
    (native as (...values: unknown[]) => void).apply(this, args);
  };
}

const book = () => workbook([{ name: "Data", cells: rowCells([["name", "qty"], ["apple", 3], ["pear", 5], ["plum", 7]]) }]);

async function watch(j: Seat, label: string, open: () => Promise<unknown>, content: () => ReturnType<Seat["node"]>): Promise<void> {
  await j.page.evaluate(() => performance.clearMeasures());
  const start = await j.page.evaluate(() => performance.now());
  const from = performance.now();
  await open();
  const opened = Math.round(performance.now() - from);
  const shown = await content().first().waitFor({ timeout: 20_000 }).then(() => true, () => false);
  console.log(`[probe] ${label}: gesture returned after ${opened} ms, ${shown ? `content after ${Math.round(performance.now() - from)} ms` : "no content within 20 s"}`);
  const trace = await j.page.evaluate((since) => ({
    wire: (window as unknown as { __wire: { at: number; way: string; text: string }[] }).__wire.filter((entry) => entry.at >= since).map((entry) => ({ ...entry, at: Math.round(entry.at - since) })),
    hops: performance.getEntriesByType("measure").filter((entry) => entry.name.startsWith("semio.hop.") && entry.startTime >= since && !/worker\./u.test(entry.name)).map((entry) => `${Math.round(entry.startTime - since)}+${Math.round(entry.duration)} ${entry.name.slice("semio.hop.".length)} ${JSON.stringify((entry as PerformanceMeasure).detail)}`),
  }), start);
  let previous = "";
  let repeats = 0;
  let lines = 0;
  for (const entry of [...trace.wire.filter((item) => !/original-turn-receipt|heartbeat/u.test(item.text) && item.text !== ""), { at: -1, way: "", text: "" }]) {
    const key = `${entry.way} ${entry.text}`;
    if (key === previous) { repeats += 1; continue; }
    if (repeats) console.log(`[probe]     (${repeats} more)`);
    previous = key;
    repeats = 0;
    if (entry.at >= 0 && lines++ < 90) console.log(`[probe]   ${entry.at} ${key.slice(0, 300)}`);
  }
  for (const hop of trace.hops.filter((line) => /refresh|invoke|turn\.yield/u.test(line)).slice(0, 80)) console.log(`[probe]   hop ${hop.slice(0, 300)}`);
  console.log(`[probe]   hops total ${trace.hops.length}`);
  if (!shown) {
    await j.cell("Data", "A2").click({ timeout: 15_000 });
    const woken = await content().first().waitFor({ timeout: 10_000 }).then(() => true, () => false);
    console.log(`[probe] ${label}: after an unrelated selection ${woken ? "the content shows" : "still no content"}`);
  }
}

const series = (name: string, prepare: (j: Seat) => Promise<void>, open: (j: Seat) => Promise<unknown>, content: (j: Seat) => ReturnType<Seat["node"]>) =>
  inBrowser(async (j) => {
    await j.page.addInitScript(spy);
    await j.page.addInitScript(() => void ((globalThis as unknown as { __semioGuestTrace: boolean }).__semioGuestTrace = true));
    j.page.on("console", (message) => { const text = message.text(); if (message.type() === "error" || /stall-|suspended|refus|fault/iu.test(text)) console.log(`[probe] console ${text.slice(0, 300)}`); });
    await j.open(book(), "Panels.xlsx", "Data", { A2: "apple" });
    await prepare(j);
    await j.page.waitForTimeout(8_000);
    await watch(j, name, () => open(j), () => content(j));
  })("en", `wake-${name}`, join(import.meta.dir, `../🗑️generated/pane/wake-${name}`)).catch((error) => console.log(`[probe] ${name} stopped: ${String(error).slice(0, 300)}`));

await series("rules", async (j) => j.select("Data", "B2:B4"), (j) => j.command("rules-conditional"), (j) => j.node("xlsx-rules-value1"));
await series("chart", async (j) => j.select("Data", "A1:B4"), (j) => j.command("insert-chart"), (j) => j.node("xlsx-drawing-title"));
await series("filter", async (j) => { await j.select("Data", "A1"); await j.press("filter"); }, (j) => j.cell("Data", "A1").locator("[data-table-filter]").click({ timeout: 30_000 }), (j) => j.page.locator('[data-ui-node-key^="xlsx-data-value-"]'));

await series(
  "apply",
  async (j) => {
    await j.select("Data", "A1");
    await j.press("filter");
    await j.page.waitForTimeout(5_000);
    await j.cell("Data", "A1").locator("[data-table-filter]").click({ timeout: 30_000 });
    await j.page.locator('[data-ui-node-key^="xlsx-data-value-"]').filter({ hasText: "pear" }).first().click({ timeout: 60_000 });
    j.page.on("console", (message) => { if (/filter-|input #/u.test(message.text())) console.log(`[probe] ledger ${message.text().slice(0, 300)}`); });
  },
  (j) => j.node("xlsx-data-apply").click({ timeout: 30_000 }),
  (j) => j.page.locator('[data-never]'),
);

await inBrowser(async (j) => {
  j.page.on("dialog", (dialog) => { console.log(`[probe] dialog ${dialog.message().slice(0, 200)}`); void dialog.accept(); });
  await j.open(book(), "Panels.xlsx", "Data", { A2: "apple" });
  await j.select("Data", "C2:C4");
  await j.command("rules-validation");
  await j.fillNode("xlsx-rules-formula1", "yes,no");
  await j.node("xlsx-rules-apply").click();
  await j.node("xlsx-rules-close").click();
  await j.select("Data", "C2");
  await j.editor("Data", "C2");
  await j.page.keyboard.type("maybe");
  await j.page.keyboard.press("Enter");
  await j.page.waitForTimeout(8_000);
  const started = performance.now();
  const download = j.page.waitForEvent("download", { timeout: 60_000 }).then(() => true, () => false);
  await j.s.clickAction("saveArtifactFile");
  console.log(`[probe] save after a refused entry: ${(await download) ? `download after ${Math.round(performance.now() - started)} ms` : "no download"}`);
})("en", "wake-save", join(import.meta.dir, "../🗑️generated/pane/wake-save")).catch((error) => console.log(`[probe] save stopped: ${String(error).slice(0, 300)}`));
