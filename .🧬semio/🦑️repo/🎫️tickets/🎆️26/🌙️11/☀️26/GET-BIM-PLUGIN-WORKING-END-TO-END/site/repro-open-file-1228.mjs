/** 📂️ File > Open of the model JSON this editor exports and of an IFC file, each also at more than 5 MB (the paged route), of a file no program opens, and File > New over an
 * edited drawing where nothing is kept. usage: BASE=url bun repro-open-file-1228.mjs <folder> */
import { createRequire } from "node:module";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const out = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6347/").replace(/\/$/, "");
const house = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏠️house/🏠️house.ifc";
const words = { en: { open: /Open/u, opened: /(Opened|Converted and opened) “/u, none: /No program here opens/u }, de: { open: /[Öö]ffnen/u, opened: /“ (umgewandelt und )?geöffnet/u, none: /Kein Programm hier öffnet/u } };
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
let failures = 0;
const check = (holds, text) => { failures += holds ? 0 : 1; console.log(`${holds ? "ok  " : "FAIL"} ${text}`); };
const session = async (language, serviceWorkers = "allow") => {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true, serviceWorkers });
  const page = await context.newPage(), driver = createDriver(page, url, out, language); page.setDefaultTimeout(20000);
  await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(12000);
  const exported = async () => (await driver.download("model.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8");
  const openFile = async (path, waits = 25000) => {
    await driver.idle();
    await driver.chooseFile(path, async () => { await page.locator('[id="ui.menuBar.file"]').click(); await page.getByRole("menuitem", { name: words[language].open }).first().click(); });
    const seen = new Set();
    for (const until = Date.now() + waits; Date.now() < until; ) { for (const line of (await page.evaluate(() => document.body.innerText)).split("\n")) if (line.includes(path.split("/").pop())) seen.add(line); await page.waitForTimeout(500); }
    return [...seen].join(" | ");
  };
  return { context, page, driver, exported, openFile };
};
for (const language of ["en", "de"]) {
  const { context, page, exported, openFile } = await session(language);
  try {
    const model = JSON.parse(await exported());
    const small = `${out}/small-${language}.json`, large = `${out}/large-${language}.json`, ifc = `${out}/house-${language}.ifc`, big = `${out}/large-${language}.ifc`, foreign = `${out}/notes-${language}.json`;
    writeFileSync(small, JSON.stringify({ ...model, project: { ...model.project, name: "Opened copy" } }));
    writeFileSync(large, JSON.stringify({ ...model, project: { ...model.project, name: "Large copy", description: "x".repeat(5_500_000) } }));
    const source = readFileSync(house, "utf8");
    writeFileSync(ifc, source);
    writeFileSync(big, source.replace("DATA;\n", `DATA;\n/*${"x".repeat(5_500_000)}*/\n`));
    writeFileSync(foreign, JSON.stringify({ notes: ["nothing a program here reads"] }));
    for (const [path, what, project] of [[small, "model JSON", "Opened copy"], [large, "model JSON of 5.5 MB", "Large copy"], [ifc, "IFC"], [big, "IFC of 5.5 MB"]]) {
      const said = await openFile(path), after = JSON.parse(await exported());
      await page.screenshot({ path: `${path}.png` });
      check(words[language].opened.test(said), `${language}, ${what}: the page says it opened, it says ${JSON.stringify(said.slice(0, 160))}`);
      check(Object.keys(after.walls).length > 0 && (project === undefined || after.project?.name === project), `${language}, ${what}: the opened document has walls (${Object.keys(after.walls).length}), project ${after.project?.name}`);
    }
    const before = await exported();
    const said = await openFile(foreign, 15000);
    check(said !== "" && !words[language].opened.test(said), `${language}, a JSON no program reads: the page says something naming the file, ${JSON.stringify(said.slice(0, 160))}`);
    check((await exported()) === before, `${language}, a JSON no program reads: the shown document is unchanged`);
    const unknown = `${out}/drawing-${language}.stl`; writeFileSync(unknown, "solid x\nendsolid x\n");
    const refused = await openFile(unknown, 12000);
    check(refused !== "", `${language}, a file of an unknown kind: the page says something naming it, ${JSON.stringify(refused.slice(0, 160))}`);
  } catch (error) { check(false, `${language}: stopped, ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${language}-stopped.png` }); }
  await context.close();
}
for (const language of ["en", "de"]) {
  const { context, page, driver, exported } = await session(language, "block");
  try {
    await driver.focus("plan"); await driver.arm("w"); await driver.enter("20, 0"); await driver.enter("24, 0"); await driver.idle(); await page.waitForTimeout(3000);
    const walls = Object.keys(JSON.parse(await exported()).walls).length;
    await driver.idle(); await page.locator('[id="ui.menuBar.file"]').click(); await page.getByRole("menuitem", { name: /(New|Neu)…/u }).first().click(); await page.waitForTimeout(2000);
    const template = page.locator('[id="command.os.os.newDocument.arg.template.input"]').first();
    if (await template.isVisible().catch(() => false)) { await template.click(); await page.locator('[role="option"][data-value="blank"]').first().click(); await page.locator('[id="command-os.os.newDocument-execute"]').first().click(); }
    const question = page.locator("[data-semio-close-guard]");
    const asked = await question.waitFor({ state: "visible", timeout: 20000 }).then(() => true, () => false);
    check(asked, `${language}, nothing kept: File > New over an edited drawing asks first`);
    if (asked) {
      await page.screenshot({ path: `${out}/${language}-asked.png` });
      console.log(`     it says ${JSON.stringify(await question.innerText())}`);
      await page.keyboard.press("Escape"); await page.waitForTimeout(3000);
      check(Object.keys(JSON.parse(await exported()).walls).length === walls, `${language}, nothing kept: Escape keeps the ${walls} walls`);
    }
  } catch (error) { check(false, `${language}, nothing kept: stopped, ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${language}-volatile-stopped.png` }); }
  await context.close();
}
await browser.close();
console.log(failures ? `${failures} checks failed` : "every check passed");
process.exit(failures ? 1 : 0);
