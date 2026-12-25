/** 🖱️ A column placed by a click in the 3D window of a turned and raised Demo House, picked and dragged at its top; then what the plan's entry field holds after typing a point. usage from the repository root: bun drag-probe.mjs <url> <folder>. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

const [url, out] = process.argv.slice(2), folder = resolve(out);
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" })).newPage();
page.setDefaultTimeout(10000);
const driver = createDriver(page, url, folder, "en"), wait = (ms) => page.waitForTimeout(ms), say = (text) => console.log(new Date().toTimeString().slice(0, 8), text);
const open = async () => { await driver.panel("Properties", "Inspection"); await wait(800); }, height = async () => { await open(); return driver.inferred("height"); };
const value = async (key) => { await open(); return driver.node(`bim-properties.${key}.input`).inputValue(); };
const set = async (key, text) => { await driver.properties(); await driver.node(`bim-properties.${key}.input`).click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(text); await page.keyboard.press("Tab"); await wait(2500); };
const row = async (label) => { for (let tries = 0; tries < 5; tries += 1) { const found = page.getByRole("treeitem").filter({ hasText: new RegExp(`^${label}`, "u") }).first(); if (await found.isVisible().catch(() => false)) return found; await driver.panel(driver.word("outliner"), "Artifact"); await wait(600); } throw new Error(`no outliner row ${label}`); };
try {
  await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await wait(8000);
  await (await row("Plot")).click({ position: { x: 60, y: 8 } }); await wait(1000); await set("elevation", "542");
  const site = await row("Plot"); if ((await site.getAttribute("aria-expanded")) === "false") { await site.focus(); await page.keyboard.press("ArrowRight"); await wait(800); }
  await (await row("House")).click({ position: { x: 60, y: 8 } }); await wait(1000); await set("origin", "6, 9"); await set("rotation", "30"); await wait(4000);
  say(`placed: origin ${await value("origin")}, rotation ${await value("rotation")}`);
  await driver.focus("world"); const before = await driver.picture("world");
  await driver.focus("world"); await driver.arm("c", "world");
  const at = await driver.within("world", 0.5, 0.55); await page.mouse.move(...at, { steps: 4 }); await wait(500); await page.mouse.click(...at); await wait(1500); await driver.idle(); await wait(2500);
  await driver.focus("world"); const { box } = await driver.compare(before, await driver.picture("world"));
  const area = await driver.surface("world").boundingBox();
  const top = box ? area.y + box.top * area.height : at[1] - 80, bottom = box ? area.y + (box.top + box.height) * area.height : at[1], x = box ? area.x + (box.left + box.width / 2) * area.width : at[0];
  say(`clicked ${at.map(Math.round)}, changed region x ${Math.round(x)} y ${Math.round(top)}..${Math.round(bottom)}`);
  await page.screenshot({ path: join(folder, "placed.png") });
  await driver.focus("world"); await driver.press("v"); await page.mouse.click(at[0], at[1] - 15); await wait(2000);
  const held = [await height(), await value("position")]; say(`picked: height ${held[0]}, position ${held[1]}`);
  await page.screenshot({ path: join(folder, "picked.png") });
  await driver.drag([x, top + 5], [x, top - 80]); await wait(3000);
  say(`after drag: height ${await height()}, position ${await value("position")}`);
  await page.screenshot({ path: join(folder, "dragged.png") });
  await driver.focus("plan"); await driver.arm("c"); await wait(800);
  const field = page.locator('[data-slot="window-search-body"] input:visible').first();
  if (!(await field.isVisible().catch(() => false))) { await driver.byId("framework.window.bimEditPlan.search.toggle").click(); await wait(800); }
  await field.click(); await wait(1000); await page.keyboard.type("7, 3", { delay: 150 }); await wait(800);
  say(`typed "7, 3" slowly, the field holds "${await field.inputValue()}"`);
  await page.screenshot({ path: join(folder, "typed.png") });
  await page.keyboard.press("Enter"); await wait(3000);
  say(`stored position ${await value("position").catch(() => "none")}`);
} catch (error) { say(`stopped: ${String(error.message).split("\n")[0]}`); await page.screenshot({ path: join(folder, "stopped.png") }).catch(() => {}); }
await browser.close();
