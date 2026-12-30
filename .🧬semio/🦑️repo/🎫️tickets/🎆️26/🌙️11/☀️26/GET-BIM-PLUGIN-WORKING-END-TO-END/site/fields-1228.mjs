/** ⌨️ Values typed one after another into the editor's fields, the model compared after each: lengths in millimetres, feet-inches and metres with Enter, Tab and a click elsewhere, a refused value and a valid one after it, undo between; German decimal commas, a name with
 * spaces, a coordinate field, a choice and the project's fields; two edits within a second. usage: BASE=url bun fields-1228.mjs <folder> [units,german,quick]; exit 1 when an edit was lost or wrong. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, parts = "units,german,quick"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6349/").replace(/\/$/, "");
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
let page, driver, failures = 0;
const open = async (language) => {
  await page?.context().close();
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true });
  page = await context.newPage(); page.setDefaultTimeout(10000); driver = createDriver(page, url, out, language);
  await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
};
const model = async () => JSON.parse((await driver.download("m.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString());
const wall = async () => (await model()).walls["w-south"];
const field = (key) => driver.node(`bim-properties.${key}.input`);
const pick = async () => {
  if (await field("base_offset").isVisible().catch(() => false)) return;
  await page.keyboard.press("Escape"); await page.mouse.click(...(await driver.within("world", 0.45, 0.62))); await page.waitForTimeout(2000); await driver.properties(); await page.waitForTimeout(1500);
};
/* A click elsewhere: the 3D window's tab, which keeps the selection and the panel. */
const leave = async (how) => { if (how === "click") await page.locator('[data-slot="mode-dock-tab"][data-window-id="bim-edit-world"] [role="tab"]').first().click(); else await page.keyboard.press(how); };
const enter = async (key, text, how) => { await field(key).click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(text); await leave(how); };
const near = (a, b) => JSON.stringify(a) === JSON.stringify(b) || (typeof a === "number" && typeof b === "number" && Math.abs(a - b) < 1e-6);
const check = (label, stored, wanted, shown = "") => { const holds = near(stored, wanted); failures += holds ? 0 : 1; console.log(`${holds ? "ok  " : "FAIL"} ${label}: stored ${JSON.stringify(stored)}, wanted ${JSON.stringify(wanted)}${shown ? `, field ${JSON.stringify(shown)}` : ""}`); };
/** One typed value: committed as `how`, then the model read. */
const one = async (label, key, text, how, read, wanted) => {
  try { await pick(); await enter(key, text, how); await page.waitForTimeout(2500); const shown = await field(key).inputValue().catch(() => "?"); check(`${label} ${key} ${JSON.stringify(text)} by ${how}`, read(await model()), wanted, shown); }
  catch (error) { failures += 1; console.log(`FAIL ${label} ${key} ${JSON.stringify(text)}: ${error.message.split("\n")[0]}`); }
};
const offset = (m) => m.walls["w-south"].base_offset;
const unit = async (index) => { await page.keyboard.press("Escape"); await driver.properties(); await page.waitForTimeout(1000); await field("length_unit").click(); await page.getByRole("option").nth(index).click(); await page.waitForTimeout(2500); const m = await model(); return (m.units ?? m.project.units)?.length ?? "Metre (none stored)"; };
const undo = async () => { await page.keyboard.press("Escape"); await leave("click"); await page.keyboard.press("ControlOrMeta+z"); await page.waitForTimeout(3000); };

const UNITS = {
  Millimetre: [3, [["300", 0.3], ["600", 0.6], ["900", 0.9], ["3 m", 3], ["500 mm", 0.5], ["250", 0.25]], ["700", 0.7]],
  "feet and inches": [4, [["1'", 0.3048], ["2'", 0.6096], ["3'", 0.9144], ["1' 6\"", 0.4572], ["4'", 1.2192], ["6\"", 0.1524]], ["5'", 1.524]],
  Metre: [1, [["0.3", 0.3], ["0.6", 0.6], ["0.9", 0.9], ["1200 mm", 1.2], ["0.5", 0.5], ["0.25", 0.25]], ["0.7", 0.7]],
};
for (const part of parts.split(",")) {
  if (part === "units") for (const [name, [index, values, after]] of Object.entries(UNITS).filter(([name]) => !process.env.ONLY || name === process.env.ONLY)) {
    await open("en"); console.log(`== ${name}, project unit now ${await unit(index)}`);
    const hows = ["Enter", "Tab", "click"];
    let last = null;
    for (const [at, [text, wanted]] of values.entries()) { await one(name, "base_offset", text, hows[at % 3], offset, wanted); last = wanted; }
    await one(name, "base_offset", "abc", "Enter", offset, last);
    console.log(`     after "abc": notices ${JSON.stringify((await page.locator('[role="alert"]').allInnerTexts()).filter(Boolean).slice(0, 2))}`);
    await one(name, "base_offset", after[0], "Tab", offset, after[1]);
    await undo(); check(`${name} undo after ${after[0]}`, offset(await model()), last);
    await one(name, "base_offset", values[0][0], "Enter", offset, values[0][1]);
    await one(name, "base_offset", values[1][0], "click", offset, values[1][1]);
    await page.screenshot({ path: `${out}/${name.replace(/ /g, "-")}.png` });
  }
  if (part === "german") {
    await open("de"); console.log("== German, metres");
    for (const [at, [text, wanted]] of [["0,3", 0.3], ["0,65", 0.65], ["1,25", 1.25], ["900 mm", 0.9], ["0,1", 0.1]].entries()) await one("de", "base_offset", text, ["Enter", "Tab", "click"][at % 3], offset, wanted);
    for (const [at, text] of ["  Wand A  ", "Wand B   ", "   Wand C"].entries()) await one("de name", "name", text, ["Enter", "Tab", "click"][at % 3], (m) => m.walls["w-south"].name, text.trim());
    await pick(); console.log(`     axis field reads ${JSON.stringify(await field("axis").inputValue())}`);
    const axis = (m) => { const { start, end } = m.walls["w-south"].axis.Line; return [start.x, start.y, end.x, end.y]; };
    for (const [at, [text, wanted]] of [["0; 0 → 7,5; 0", [0, 0, 7.5, 0]], ["0; 0 → 7; 0,25", [0, 0, 7, 0.25]], ["0; 0 → 8; 0", [0, 0, 8, 0]]].entries()) await one("de coordinate", "axis", text, ["Enter", "Tab", "click"][at % 3], axis, wanted);
    for (const nth of [1, 0, 1]) {
      await pick(); await field("phase").click(); const options = await page.getByRole("option").allInnerTexts(); await page.getByRole("option").nth(nth).click(); await page.waitForTimeout(2500);
      console.log(`     choice phase: picked ${JSON.stringify(options[nth])} of ${JSON.stringify(options)} -> stored ${JSON.stringify((await wall()).phase)}`);
    }
    await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); await driver.properties(); await page.waitForTimeout(1500);
    for (const [key, texts] of [["name", ["Haus Eins", "Haus Zwei", "Haus Drei"]], ["number", ["P-1", "P-2", "P-3"]], ["author", ["Anna", "Bea", "Cem"]], ["client", ["K1", "K2", "K3"]]]) for (const [at, text] of texts.entries()) {
      try { await enter(key, text, ["Enter", "Tab", "click"][at % 3]); await page.waitForTimeout(2500); check(`project ${key} ${text}`, (await model()).project[key] ?? null, text, await field(key).inputValue()); }
      catch (error) { failures += 1; console.log(`FAIL project ${key} ${text}: ${error.message.split("\n")[0]}`); }
    }
    await page.screenshot({ path: `${out}/german.png` });
  }
  if (part === "quick") for (const [name, index, pairs] of [["metres", 1, [["0.2", "0.4", 0.4], ["0.6", "0.8", 0.8], ["1", "1.2", 1.2]]], ["millimetres", 3, [["200", "400", 0.4], ["600", "800", 0.8], ["1000", "1200", 1.2]]]]) {
    await open("en"); console.log(`== two edits within a second, ${name}, unit ${await unit(index)}`);
    for (const [first, second, wanted] of pairs) {
      await pick(); const from = Date.now(); await enter("base_offset", first, "Enter"); await enter("base_offset", second, "Enter"); const took = Date.now() - from; await page.waitForTimeout(4000);
      check(`${name} ${first} then ${second} in one field (${took} ms)`, offset(await model()), wanted, await field("base_offset").inputValue());
    }
    for (const [turn, [value, , ]] of pairs.entries()) {
      await pick(); const from = Date.now(); await enter("base_offset", value, "Tab"); await enter("name", `Quick ${turn}`, "Enter"); const took = Date.now() - from; await page.waitForTimeout(4000);
      const stored = await wall(); check(`${name} offset ${value} then name in another field (${took} ms)`, [stored.base_offset, stored.name], [name === "metres" ? Number(value) : Number(value) / 1000, `Quick ${turn}`]);
    }
  }
}
await browser.close();
console.log(failures ? `[fields] ${failures} failed` : "[fields] all passed");
process.exit(failures ? 1 : 0);
