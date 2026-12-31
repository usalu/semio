/** 🧰️ What the 1229 acceptance scripts share: the folder of the run, one installed Chrome, a visit with the driver, the examples, exports and the import of a model file. */
import { createRequire } from "node:module";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createDriver } from "../bim-editor-driver.ts";

export const TICKET = join(dirname(fileURLToPath(import.meta.url)), "..");
export const BASE = (process.env.BASE ?? "http://127.0.0.1:6350/").replace(/\/$/, "");
export const TAG = new URL(BASE).port;
export const out = (...parts) => { const path = join(TICKET, "🗑️generated", "acc1229", ...parts); mkdirSync(path, { recursive: true }); return path; };
export const save = (folder, name, value) => writeFileSync(join(folder, name), typeof value === "string" || Buffer.isBuffer(value) ? value : JSON.stringify(value, null, 1));
export const EXAMPLES = { demo: "", house: "?example=house", office: "?example=office" };

/** 🌐 Loads the governed browser policy and installed Playwright without launching it. */
export async function browserRuntime() {
  const source = process.env.BIM_SOURCE_ROOT ?? process.cwd();
  const load = path => import(pathToFileURL(resolve(source, path)).href);
  const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
  process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoPlaywrightBrowsersPath(process.cwd());
  const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
  const { chromium } = createRequire(join(TICKET, "site", "x.js"))("playwright");
  return { chromium, browserLaunchOptionsV1, launchBrowserV1 };
}

export async function launch() {
  const { chromium } = createRequire(join(TICKET, "site", "x.js"))("playwright");
  return chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
}

export async function visit(browser, folder, { example = "demo", language = "en", viewport = { width: 1600, height: 1000 }, base = BASE } = {}) {
  const context = await browser.newContext({ viewport, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true }), page = await context.newPage(), errors = [], console_ = [];
  page.setDefaultTimeout(30000);
  page.on("console", (line) => { if (["error", "warning"].includes(line.type()) && !/CLIPDIAG/.test(line.text())) console_.push(`${line.type()} ${line.text().slice(0, 300)}`); });
  page.on("pageerror", (error) => errors.push(error.message.slice(0, 300)));
  const driver = createDriver(page, base, folder, language);
  const ready = async (wait = 8000) => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 180000 }); await page.waitForTimeout(wait); };
  await page.goto(`${base}/${EXAMPLES[example]}`); await ready(example === "demo" ? 8000 : 20000);
  const download = async (name, format, window = "plan", limit = 40000) => {
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: limit }), driver.action(window, "exportModel", { format })]);
    const path = join(folder, name); await file.saveAs(path);
    const close = page.getByText(/^(Close|Schließen)$/u).locator("visible=true").first(); if (await close.isVisible().catch(() => false)) await close.click({ timeout: 2000 }).catch(() => {});
    const open = page.locator('[id$=".exportModel-execute"]').locator("visible=true").first(); if (await open.isVisible().catch(() => false)) await page.locator('[id="framework.category.command"]').first().click({ timeout: 2000 }).catch(() => {});
    const pane = page.locator('[data-slot="window-action-pane"]').locator("visible=true").first(); if (await pane.isVisible().catch(() => false)) await page.locator('[id$=".engagement.toggle"]').locator("visible=true").first().click({ timeout: 2000 }).catch(() => {});
    return readFileSync(path);
  };
  const model = async (name = "model.json") => JSON.parse((await download(name, "json")).toString("utf8"));
  const shot = (name) => page.screenshot({ path: join(folder, `${name}.png`) });
  const importFile = async (path) => {
    await driver.idle();
    await driver.chooseFile(path, async () => { await driver.command("importModel"); await page.waitForTimeout(800); const execute = page.locator('[id$=".importModel.execute"], [id$=".importModel-execute"]').first(); if (await execute.isVisible().catch(() => false)) await execute.click(); });
  };
  const untilWalls = async (expected, limit = 600000) => {
    const started = Date.now(); let walls = -1;
    while (Date.now() - started < limit) { walls = (await driver.counts().catch(() => ({}))).wall ?? -1; if (walls === expected) return (Date.now() - started) / 1000; await page.waitForTimeout(2000); }
    throw new Error(`only ${walls} of ${expected} walls after ${limit / 1000} s`);
  };
  return { context, page, driver, errors, console: console_, ready, download, model, shot, importFile, untilWalls, close: () => context.close() };
}

/** ✖️ The Family House `copies` times side by side as a model file, `spacing` metres apart. */
export async function copiesFile(browser, folder, copies, spacing = 20) {
  const { multiply } = await import("./import-large-1228.mjs");
  const source = await visit(browser, folder, { example: "house" });
  const data = multiply(await source.model("house-source.json"), copies, spacing);
  await source.close();
  data.project = { ...data.project, name: `House x${copies}` };
  const file = join(folder, `house-x${copies}.json`);
  writeFileSync(file, JSON.stringify(data));
  return { file, walls: Object.keys(data.walls).length, data };
}
