/** 🔁️ An example chosen in the header, unchanged or with one wall drawn, then a reload: the same example and the same walls come back, the picker names it, and a second tab leaves
 * the first as it is, in English and in German. usage: BASE=url bun repro-example-reload-1228.mjs <folder> */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const out = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, "");
const names = { en: { demo: "Demo House", house: "Family House", office: "Office Building" }, de: { demo: "Demo-Haus", house: "Einfamilienhaus", office: "Bürogebäude" } };
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
let failures = 0;
const check = (holds, text) => { failures += holds ? 0 : 1; console.log(`${holds ? "ok  " : "FAIL"} ${text}`); };
for (const language of ["en", "de"]) for (const edit of [false, true]) {
  const name = names[language], label = `${language}, ${edit ? "one wall drawn" : "nothing changed"}`;
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true });
  const page = await context.newPage(), driver = createDriver(page, url, out, language); page.setDefaultTimeout(20000);
  const ready = async (shown) => { await shown.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await shown.waitForTimeout(12000); };
  const picker = (shown) => shown.locator('[id="playground.navbar.fixture"]').first();
  const choose = async (shown, example) => { await picker(shown).click(); await shown.getByRole("option", { name: example }).first().click(); await shown.waitForTimeout(15000); };
  const walls = async () => Object.keys(JSON.parse((await driver.download(`${language}-${edit}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString()).walls).length;
  try {
    await page.goto(`${url}/`); await ready(page);
    await choose(page, name.house);
    if (edit) { await driver.focus("plan"); await driver.arm("w"); await driver.enter("20, 0"); await driver.enter("24, 0"); await driver.idle(); await page.waitForTimeout(6000); }
    const before = await walls();
    await driver.idle(); await page.reload(); await ready(page); await page.screenshot({ path: `${out}/${language}-${edit}-reloaded.png` });
    check((await picker(page).innerText()).includes(name.house), `${label}: after the reload the picker names ${name.house}, it says ${await picker(page).innerText()}`);
    const after = await walls();
    check(after === before, `${label}: ${before} walls before the reload, ${after} after it`);
    const second = await context.newPage(); await second.goto(`${url}/`); await ready(second);
    check((await picker(second).innerText()).includes(name.house), `${label}: a new tab opens ${name.house}, it says ${await picker(second).innerText()}`);
    await choose(second, name.office);
    check((await picker(page).innerText()).includes(name.house), `${label}: the first tab keeps naming ${name.house} while the second one shows ${name.office}`);
    await second.reload(); await ready(second);
    check((await picker(second).innerText()).includes(name.office), `${label}: the second tab reloads into ${name.office}, it says ${await picker(second).innerText()}`);
  } catch (error) { check(false, `${label}: stopped, ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${language}-${edit}-stopped.png` }); }
  await context.close();
}
await browser.close();
console.log(failures ? `${failures} checks failed` : "every check passed");
process.exit(failures ? 1 : 0);
