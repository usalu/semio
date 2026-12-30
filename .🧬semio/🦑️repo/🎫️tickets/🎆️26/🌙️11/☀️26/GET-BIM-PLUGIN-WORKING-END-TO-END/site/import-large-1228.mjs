/** 📦️ Large model files (waits for build 16): (a) the Family House as JSON (127 KB), (b) the Office Building as IFC4, (c) the Office Building as JSON multiplied to about `size` MB. Each is imported into a fresh visit; measured: time until the
 * imported project is on screen, the longest gap between animation frames and whether a menu opens while it runs, and that the walls are still there after a reload.
 * usage from the repository root: BASE=url bun import-large-1228.mjs <folder> [a,b,c] [size in MB, 3 to 10]; exit 1 names every failed case. */
import { createRequire } from "node:module";
import { mkdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

/** ✖️ The model `copies` times side by side, `spacing` metres apart: every element of the keyed collections that stands in a storey is copied that much further east under a new id, its hosted openings with it; types, storeys and views stay. */
export function multiply(model, copies, spacing = 1000) {
  const moved = (value, east) => {
    if (Array.isArray(value)) return value.map((one) => moved(one, east));
    if (!value || typeof value !== "object") return value;
    const out = Object.fromEntries(Object.entries(value).map(([key, one]) => [key, moved(one, east)]));
    if (typeof out.x === "number" && typeof out.y === "number" && !("z" in out)) out.x += east;
    return out;
  };
  const placed = Object.entries(model).filter(([, rows]) => rows && typeof rows === "object" && !Array.isArray(rows) && Object.values(rows).length && Object.values(rows).every((row) => row && typeof row === "object" && ("storey" in row || "host" in row) && !("elevation" in row) && !("kind" in row && "scale" in row)));
  const ids = new Set(placed.flatMap(([, rows]) => Object.keys(rows)));
  const renamed = (value, turn) => Array.isArray(value) ? value.map((one) => renamed(one, turn)) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([key, one]) => [key, renamed(one, turn)])) : typeof value === "string" && ids.has(value) ? `${value}-x${turn}` : value;
  const out = structuredClone(model);
  for (let turn = 1; turn < copies; turn += 1) for (const [key, rows] of placed) for (const [id, row] of Object.entries(rows)) out[key][`${id}-x${turn}`] = moved(renamed(row, turn), turn * spacing);
  return out;
}

async function main(folder, cases, size) {
  const url = (process.env.BASE ?? "http://127.0.0.1:6347/").replace(/\/$/, ""), { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
  mkdirSync(folder, { recursive: true });
  const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
  const failed = [];
  const visit = async (name) => {
    const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true }), page = await context.newPage(), errors = [];
    page.setDefaultTimeout(60000);
    page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 300)));
    const driver = createDriver(page, url, folder, "en");
    const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(8000); };
    const example = async (title) => { await page.getByRole("combobox").filter({ hasText: /Demo House|Family House|Office Building|No example/u }).first().click(); await page.getByRole("option", { name: title, exact: true }).first().click(); await page.waitForTimeout(20000); };
    const save = async (file, format) => { const bytes = await driver.download(file, () => driver.action("plan", "exportModel", { format })); return bytes; };
    const model = async (file) => JSON.parse((await save(file, "json")).toString("utf8"));
    await page.goto(`${url}/`); await ready();
    return { context, page, errors, driver, ready, example, save, model };
  };
  for (const name of cases.split(",")) {
    try {
      const source = await visit(name);
      await source.example(name === "a" ? "Family House" : "Office Building");
      let file = join(folder, `${name}.${name === "b" ? "ifc" : "json"}`), expected;
      if (name === "b") { await source.save("b.ifc", "ifc4"); expected = Object.keys((await source.model("b-source.json")).walls).length; }
      else {
        let data = await source.model(`${name}-source.json`);
        if (name === "c") { const one = JSON.stringify(data).length; data = multiply(data, Math.max(2, Math.ceil((size * 1e6) / one))); }
        data.project = { ...data.project, name: `Import ${name}` };
        writeFileSync(file, JSON.stringify(data)); expected = Object.keys(data.walls).length;
      }
      await source.context.close();
      const run = await visit(name), { page, driver } = run;
      await page.evaluate(() => { window.__gap = 0; let last = performance.now(); const tick = (now) => { window.__gap = Math.max(window.__gap, now - last); last = now; requestAnimationFrame(tick); }; requestAnimationFrame(tick); });
      let started = 0;
      await driver.chooseFile(file, async () => { await driver.command("importModel"); await page.waitForTimeout(800); started = Date.now(); const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first(); if (await execute.isVisible().catch(() => false)) await execute.click(); });
      started ||= Date.now();
      await page.waitForTimeout(1000);
      const asked = Date.now(); await page.locator('[id="ui.menuBar.help"]').click({ timeout: 60000 }); await page.getByRole("menuitem").first().waitFor({ timeout: 60000 }); const answered = Date.now() - asked; await page.keyboard.press("Escape");
      /* On screen: the Properties summary states the walls of the file. */
      let walls = -1; while (Date.now() - started < 600000 && walls !== expected) { await page.waitForTimeout(2000); walls = (await driver.counts().catch(() => ({}))).wall ?? -1; }
      const seconds = (Date.now() - started) / 1000, gap = Math.round(await page.evaluate(() => window.__gap));
      await page.screenshot({ path: join(folder, `${name}-imported.png`) });
      await page.waitForTimeout(8000); await page.reload(); await run.ready();
      const again = (await driver.counts().catch(() => ({}))).wall ?? -1;
      await page.screenshot({ path: join(folder, `${name}-reloaded.png`) });
      const holds = walls === expected && again === expected && !run.errors.some((line) => /panic|dead|InvariantViolated|exceeds/u.test(line));
      if (!holds) failed.push(name);
      console.log(`${holds ? "ok" : "FAILED"} ${name}: ${statSync(file).size} bytes, ${expected} walls; on screen after ${seconds} s (${walls}), longest frame gap ${gap} ms, menu answered in ${answered} ms, after reload ${again}${holds ? "" : ` ${JSON.stringify([...new Set(run.errors)].slice(0, 3))}`}`);
      await run.context.close();
    } catch (error) { failed.push(name); console.log(`FAILED ${name}: ${String(error.message).split("\n")[0].slice(0, 200)}`); }
  }
  await browser.close();
  process.exit(failed.length ? 1 : 0);
}

if (import.meta.main) await main(process.argv[2], process.argv[3] ?? "a,b,c", Number(process.argv[4] ?? 5));
