/** ➕️ A `+` on a pool row while the geometry job of a restock runs, `TRIES` times with a fresh page each: prints the milliseconds until the row's count changed and, over 10 s, what the shell and the console said. usage (cwd S26): SOURCING_URL=… LABEL=name bun settle-plus-dec29.ts */
import "./journeys/setup.ts";
import { chromium } from "../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { open } from "./journeys/ui.ts";

const tries = Number(process.env.TRIES ?? 8);
const browser = await chromium.launch();
const times: number[] = [];
let late = 0;
for (let attempt = 0; attempt < tries; attempt += 1) {
  const editor = await open(browser, attempt % 2 ? "de" : "en");
  const { page } = editor;
  const spoken: string[] = [];
  page.on("console", (message) => { if (message.type() === "error" || /refused|superseded|cancelled|stalled/i.test(message.text())) spoken.push(`${Math.round(performance.now())} ${message.text().slice(0, 300)}`); });
  await page.locator('[id$="/sourcing-pool-restock"]').click();
  await page.waitForFunction(() => /282 (of|von) 282/.test(document.body.innerText), undefined, { timeout: 120_000 }).catch(() => undefined);
  await page.waitForTimeout([0, 500, 1500, 3000][attempt % 4]!);
  const row = page.locator("tbody tr[data-row-id]").nth(3 + (attempt % 5));
  const count = row.locator("input").first();
  const before = await count.inputValue();
  const started = Date.now();
  await row.locator('[data-stepper-control="increment"]').click({ timeout: 30_000 });
  const clicked = Date.now() - started;
  let after = before;
  while (Date.now() - started < 30_000 && (after = await count.inputValue().catch(() => before)) === before) await page.waitForTimeout(100);
  const took = Date.now() - started;
  times.push(took);
  if (after === before || took > 10_000) { late += 1; console.log(process.env.LABEL, "try", attempt, "late", took, "click", clicked, "value", before, "->", after); for (const line of spoken.slice(-8)) console.log("   ", line); }
  else console.log(process.env.LABEL, "try", attempt, "ms", took, "click", clicked);
  await page.context().close();
}
console.log(process.env.LABEL, "late", late, "of", tries, "median", [...times].sort((a, b) => a - b)[times.length >> 1]);
await browser.close();
