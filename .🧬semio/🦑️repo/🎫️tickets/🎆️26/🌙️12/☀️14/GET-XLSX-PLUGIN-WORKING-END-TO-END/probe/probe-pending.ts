/** 🔬️ Does a surface stay pending after the column's filter button: every message between page and guest worker after it, grouped by second and shape, and
 * every guest trace line of a receiving step. Usage: `bun probe-pending.ts` */
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

function spy(): void {
  const log: { at: number; way: string; text: string }[] = [];
  (window as unknown as { __wire: typeof log }).__wire = log;
  const shape = (data: unknown): string => {
    const found = new Set<string>();
    const walk = (value: unknown, depth: number) => {
      if (!value || typeof value !== "object" || ArrayBuffer.isView(value) || depth > 5 || found.size > 10) return;
      for (const [key, item] of Object.entries(value)) {
        if (/^(kind|type|tag|status|ingress)$/u.test(key) && typeof item === "string" && item.length < 50) found.add(item);
        walk(item, depth + 1);
      }
    };
    walk(data, 0);
    return [...found].join(",");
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

await inBrowser(async (j) => {
  let from = 0;
  let lines = 0;
  j.page.on("console", (message) => { const text = message.text(); if (/receiving|quantum|no-plan|clipped|stall-|suspended|pending/iu.test(text) && !/stallprobe|noteShellCommand/u.test(text) && lines++ < 60) console.log(`[probe] guest ${from ? Math.round(performance.now() - from) : "before"}: ${text.slice(0, 300)}`); });
  await j.page.addInitScript(() => void ((globalThis as unknown as { __semioGuestTrace: boolean }).__semioGuestTrace = true));
  await j.page.addInitScript(spy);
  await j.open(workbook([{ name: "Sales", cells: rowCells([["name", "amount"], ["a", 40], ["b", 30], ["c", 20], ["d", 10]]) }]), "Sales.xlsx", "Sales", { A2: "a" });
  await j.select("Sales", "A1");
  await j.press("filter");
  await j.page.waitForTimeout(8_000);
  for (let round = 1; round <= 2; round += 1) {
    const start = await j.page.evaluate(() => performance.now());
    from = performance.now();
    await j.cell("Sales", "A1").locator("[data-table-filter]").click({ timeout: 30_000 });
    const values = j.page.locator('[data-ui-node-key^="xlsx-data-value-"]');
    const shown = await values.first().waitFor({ timeout: 30_000 }).then(() => true, () => false);
    console.log(`[probe] opening ${round}: ${shown ? `values after ${Math.round(performance.now() - from)} ms` : "no values within 30 s"}`);
    const wire = await j.page.evaluate((since) => (window as unknown as { __wire: { at: number; way: string; text: string }[] }).__wire.filter((entry) => entry.at >= since).map((entry) => ({ ...entry, at: entry.at - since })), start);
    const seconds = new Map<string, number>();
    for (const entry of wire) if (!entry.text.startsWith("original-turn-receipt")) seconds.set(`${Math.floor(entry.at / 1000)}s ${entry.way} ${entry.text}`, (seconds.get(`${Math.floor(entry.at / 1000)}s ${entry.way} ${entry.text}`) ?? 0) + 1);
    for (const [key, count] of [...seconds].slice(0, 70)) console.log(`[probe]   ${key} x${count}`);
    await j.page.keyboard.press("Escape");
    await j.page.waitForTimeout(8_000);
  }
})("en", "pending", join(import.meta.dir, "../🗑️generated/pane/pending")).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
