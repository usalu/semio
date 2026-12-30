/** ⏹️ Stops the running geometry job `TRIES` times in one page and watches for 6 s whether "stopped" holds; prints every try that did not, with what the shell dispatched meanwhile. usage (cwd S26): SOURCING_URL=… LABEL=name bun settle-stop-dec29.ts */
import "./journeys/setup.ts";
import { chromium } from "@playwright/test";
import { open } from "./journeys/ui.ts";

const tries = Number(process.env.TRIES ?? 12);
const browser = await chromium.launch();
let stops = 0, broken = 0, finishedFirst = 0;
for (let attempt = 0; attempt < tries; attempt += 1) {
  const editor = await open(browser, "en");
  const { page } = editor;
  const spoken: string[] = [];
  page.on("console", (message) => { if (/evaluateGeometry|resumeGeometry|dispatchAction|superseded|cancel|refused/i.test(message.text())) spoken.push(`${Math.round(performance.now())} ${message.text().slice(0, 300)}`); });
  const status = editor.node("sourcing-preview-geometry");
  const cancel = editor.preview().locator('[id*="framework.operation."][id$=".cancel"]').first();
  const text = async () => ((await status.count()) > 0 ? (await status.innerText({ timeout: 1000 }).catch(() => "(gone)")).replace(/\s+/g, " ").slice(0, 90) : "(none)");
  await page.locator('[id$="/sourcing-pool-restock"]').click();
  await page.waitForFunction(() => /282 of 282/.test(document.body.innerText), undefined, { timeout: 120_000 });
  await editor.select("wood-slabs-clt-160-5s").catch(() => undefined);
  await editor.reveal("sourcing-field-length");
  const input = await editor.control("sourcing-field-length");
  await input.fill(String(17 - 0.2 * (attempt % 8)));
  await input.press("Enter");
  if (!(await cancel.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false))) { finishedFirst += 1; await page.context().close(); continue; }
  spoken.length = 0;
  await cancel.click({ timeout: 3000 }).catch(() => undefined);
  const seen: string[] = [];
  let stopped = false, failed = false;
  for (let sample = 0; sample < 32; sample += 1) {
    const now = await text();
    if (seen.at(-1)?.replace(/\d+/g, "") !== now.replace(/\d+/g, "")) seen.push(now);
    if (/stopped/i.test(now)) stopped = true;
    else if (stopped) failed = true;
    await page.waitForTimeout(250);
  }
  if (stopped) stops += 1;
  if (failed) { broken += 1; console.log("try", attempt, "stopped did not hold", JSON.stringify(seen)); for (const line of spoken.slice(-15)) console.log("   ", line); }
  else if (!stopped) console.log("try", attempt, "never said stopped", JSON.stringify(seen));
  await page.context().close();
}
console.log(process.env.LABEL, "tries", tries, "stopped", stops, "did not hold", broken, "finished before cancel", finishedFirst);
await browser.close();
