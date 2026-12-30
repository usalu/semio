/** 🧮️ One model file brought into a fresh visit, by Import Model or by File > Open, with the runtime diagnostics on: a timeline of when the walls, the 3D geometry and the guest memory change, the peak and settled memory, the console lines in order, and (with `edit`) whether one more wall can be drawn.
 * usage: BASE=url bun measure-import-1228.mjs <folder> <file> [import|open] [seconds to wait] [edit] ; `copies <source.json> <n> <out.json> [spacing in metres]` as the first word writes the source `n` times side by side. */
import { createRequire } from "node:module";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { chooseBim, openFile, openWith } from "../bim-acceptance-gaps.ts";
import { guestMemoryBytes } from "../bim-editor-speed.ts";
import { multiply } from "./import-large-1228.mjs";

if (process.argv[2] === "copies") {
  const [source, copies, out, spacing = "1000"] = process.argv.slice(3), model = multiply(JSON.parse(readFileSync(source, "utf8")), Number(copies), Number(spacing));
  model.project = { ...model.project, name: `Times ${copies}` }; writeFileSync(out, JSON.stringify(model));
  console.log(`${basename(out)}: ${statSync(out).size} bytes, ${Object.keys(model.walls).length} walls`); process.exit(0);
}
const [folder, file, route = "import", wait = "240", edit] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6347/").replace(/\/$/, "");
mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const page = await context.newPage(), driver = createDriver(page, url, folder, "en"); page.setDefaultTimeout(30000);
const tag = `${route}-${basename(file)}`, lines = []; let zero = 0, peak = 0, last = 0, peakAt = 0;
const now = () => (zero ? ((Date.now() - zero) / 1000).toFixed(1) : "-");
page.on("console", (message) => {
  const text = message.text(), bytes = guestMemoryBytes(text);
  if (bytes !== null) { last = bytes; if (bytes > peak) { peak = bytes; peakAt = now(); } }
  if (zero && (bytes !== null || ["error", "warning"].includes(message.type()) || /import|parse|command|loaded|analys|infer|memory|budget|refus|fault|archive/iu.test(text))) lines.push(`${now()} ${message.type()} ${text.replace(/\s+/g, " ").slice(0, 260)}`);
});
const timeline = [];
try {
  await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(8000);
  await driver.properties(); await page.waitForTimeout(2000);
  const read = () => page.evaluate(() => { const row = document.querySelector('[id*="/bim-properties.summary.wall"]:not([id*="wall-type"]):not([id*="wall_type"])'); const world = document.querySelector('[data-surface-id="window:bim-edit-world"]'); return { walls: Number(row?.innerText.split("\n").at(-1)?.replace(/\D/g, "") ?? -1), revision: world?.getAttribute("data-world-geometry-revision") ?? "", progress: [...document.querySelectorAll('progress, [role="progressbar"]')].filter((e) => e.getClientRects().length).length, said: [...new Set([...document.querySelectorAll('[role="alert"]')].map((e) => e.innerText.replace(/\n/g, " ").trim()).filter(Boolean))].join(" / ").slice(0, 160), updating: /updating|loading|importing|opening/iu.test(document.body.innerText) }; });
  const before = await read(), memoryBefore = last;
  if (route === "import") await driver.chooseFile(file, async () => { await driver.command("importModel"); await page.waitForTimeout(800); zero = Date.now(); const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first(); if (await execute.isVisible().catch(() => false)) await execute.click(); });
  else { zero = Date.now(); await openFile(driver, file); const dialog = openWith(driver); if (await dialog.waitFor({ state: "visible", timeout: 15000 }).then(() => true, () => false)) await chooseBim(driver, dialog); }
  zero ||= Date.now();
  let previous = JSON.stringify(before), quiet = Date.now();
  while (Date.now() - zero < Number(wait) * 1000) {
    await page.waitForTimeout(1000);
    const state = await read().catch((error) => ({ error: error.message.slice(0, 80) })), text = JSON.stringify(state);
    if (text !== previous) { timeline.push(`${now()} ${text}`); previous = text; quiet = Date.now(); }
    if (state.walls > before.walls && !state.progress && Date.now() - quiet > 20000) break;
  }
  await page.screenshot({ path: join(folder, `${tag}.png`) });
  const end = await read();
  console.log(`${tag}: ${statSync(file).size} bytes; walls ${before.walls} -> ${end.walls}; guest memory before ${(memoryBefore / 1e6).toFixed(0)} MB, peak ${(peak / 1e6).toFixed(0)} MB at ${peakAt} s, settled ${(last / 1e6).toFixed(0)} MB`);
  console.log(`timeline ${timeline.slice(0, 14).join(" | ")}`);
  if (edit && end.walls > before.walls) {
    await driver.focus("plan"); await driver.arm("w"); const started = Date.now(); await driver.enter("0, -30"); await driver.enter("4<0"); await driver.idle();
    let walls = end.walls; while (walls === end.walls && Date.now() - started < 60000) { await page.waitForTimeout(500); await driver.properties(); walls = (await read()).walls; }
    await page.screenshot({ path: join(folder, `${tag}-edited.png`) });
    console.log(`edit: walls ${end.walls} -> ${walls} after ${((Date.now() - started) / 1000).toFixed(1)} s; guest memory ${(last / 1e6).toFixed(0)} MB`);
  }
} catch (error) { console.log(`${tag}: stopped ${error.message.split("\n")[0]}`); await page.screenshot({ path: join(folder, `${tag}-stopped.png`) }).catch(() => {}); }
writeFileSync(join(folder, `${tag}.console.txt`), lines.join("\n"));
console.log(lines.filter((line) => !/TRIAGE/.test(line)).filter((line, at, all) => at < 12 || at > all.length - 8).join("\n"));
await browser.close();
