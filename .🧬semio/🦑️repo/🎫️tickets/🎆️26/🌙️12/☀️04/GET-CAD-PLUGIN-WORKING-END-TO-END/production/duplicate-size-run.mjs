/** 📐️ The smallest size at which duplicating everything traps: a new document filled by import to N objects, select all, duplicate, several times each, every run fresh.
 * usage: duplicate-size-run.mjs <url>   SIZES=100,200,300 TIMES=3 */
import { readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], sleep = ms => new Promise(r => setTimeout(r, ms));
const shape = "#cad-play-shape .semio-world-3d-host", dir = `${tmpdir()}/duplicate-size-${new URL(url).port}`;
const full = JSON.parse(readFileSync(new URL("./full-copy-500.json", import.meta.url), "utf8"));
for (const size of (process.env.SIZES ?? "100,200,300").split(",").map(Number)) for (let run = 1; run <= Number(process.env.TIMES ?? 3); run++) {
  rmSync(dir, { recursive: true, force: true });
  const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
  let said;
  try {
    const page = anchorDrawing(await context.newPage()), lines = [];
    page.on("console", m => { if (m.type() === "error") lines.push(m.text().replace(/\s+/g, " ").slice(0, 300)); });
    const count = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").length, shape).catch(() => 0);
    const chosen = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape).catch(() => 0);
    await page.goto(url); await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 200000 }); await sleep(6000);
    await page.mouse.click(680, 250); await sleep(500);
    await page.getByText("New document", { exact: true }).click(); await sleep(7000); await page.mouse.click(680, 250); await sleep(500);
    const part = structuredClone(full); const held = part.models.find(m => m.id === "spatial.shape").semioModel; held.elements = held.elements.slice(0, size - 15);
    await page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await page.locator("#cad-play-shape").getByPlaceholder("Search entries").fill("port"); await sleep(600);
    const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("button", { name: "Import CAD File" }).click()]);
    await chooser.setFiles({ name: "part.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(part)) });
    for (let t = Date.now(); Date.now() - t < 180000 && (await count()) < size; ) await sleep(500);
    await sleep(6000); await page.keyboard.press("Escape"); await page.mouse.click(680, 250); await sleep(600);
    await page.keyboard.press("Meta+a"); for (let t = Date.now(); Date.now() - t < 40000 && await chosen() < size; ) await sleep(300); await sleep(4000);
    const before = await count(), picked = await chosen();
    lines.length = 0;
    const from = Date.now(), trapped = () => lines.find(l => /actor-trapped|InvariantViolated/.test(l));
    await page.getByText("Actions", { exact: true }).first().click(); await sleep(900);
    await page.locator("[role^=menuitem]").filter({ hasText: /(?<![\p{L}])Duplicate Object(?![\p{L}])/u }).last().click({ timeout: 15000 });
    while (Date.now() - from < 90000 && !trapped() && await count() < 2 * before) await sleep(500);
    const took = ((Date.now() - from) / 1000).toFixed(1);
    await sleep(8000);
    said = `${before} objects, ${picked} selected: ${trapped() ? "TRAP" : (await count()) === 2 * before ? "whole" : "NOTHING HAPPENED"} after ${took} s${trapped() ? ` (${/InvariantViolated: [^.]*/.exec(trapped())?.[0].slice(0, 90) ?? "other"})` : ""}`;
  } catch (error) {
    said = `script stopped: ${error.message.split("\n")[0].slice(0, 160)}`;
  }
  console.log(`size ${size} run ${run}: ${said}`);
  await context.close().catch(() => {});
  rmSync(dir, { recursive: true, force: true });
}
