/** 🖐️ One Chrome kept open and driven step by step: every file `<folder>/in/<n>.js` is run as the body of an async function of `page`, `driver` and `shot`, its return value and the console errors written to `<folder>/out/<n>.txt`. A file `<folder>/in/quit` ends it. usage: BASE=url bun hands-1228.mjs <folder> */
import { createRequire } from "node:module";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const folder = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, ""), input = join(folder, "in"), output = join(folder, "out");
mkdirSync(input, { recursive: true }); mkdirSync(output, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
let page, driver, lines = [];
const open = async (locale = "en-GB") => {
  await page?.context().close();
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale, acceptDownloads: true });
  page = await context.newPage(); page.setDefaultTimeout(8000);
  page.on("console", (line) => ["error", "warning"].includes(line.type()) && lines.push(line.text().slice(0, 250)));
  driver = createDriver(page, url, folder, locale.startsWith("de") ? "de" : "en");
  await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(8000);
};
const shot = (name) => page.screenshot({ path: join(folder, `${name}.png`) });
const Run = Object.getPrototypeOf(async () => {}).constructor;
for (const until = Date.now() + 3600000; Date.now() < until && !existsSync(join(input, "quit")); await Bun.sleep(300)) {
  for (const file of readdirSync(input).filter((one) => one.endsWith(".js"))) {
    const code = readFileSync(join(input, file), "utf8"); renameSync(join(input, file), join(input, `${file}.done`));
    lines = []; let said;
    try { said = await new Run("get", "shot", "start", `let { page, driver } = get(); const open = async (locale) => { await start(locale); ({ page, driver } = get()); };\n${code}`)(() => ({ page, driver }), shot, open); if (code.includes("await open(")) said ??= "opened"; }
    catch (error) { said = `ERROR ${String(error.message).slice(0, 500)}`; }
    writeFileSync(join(output, file.replace(/\.js$/, ".txt")), `${typeof said === "string" ? said : JSON.stringify(said)}\n${[...new Set(lines)].slice(0, 5).join("\n")}\n`);
  }
}
await browser.close();
