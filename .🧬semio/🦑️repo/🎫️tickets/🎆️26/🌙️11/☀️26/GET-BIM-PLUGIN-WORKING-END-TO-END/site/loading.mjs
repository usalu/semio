/** 📊️ The first visit on a slow line that breaks off once: progress with numbers in the visitor's language, the honest message, "try again", the drawn editor at the end.
 * usage from the repository root: bun loading.mjs <deploy folder> <work folder> [en,de] */
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [site, work, languages = "en,de"] = process.argv.slice(2), out = resolve(work);
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
mkdirSync(out, { recursive: true });
let failures = 0;
const check = (name, holds, detail = "") => { if (!holds) failures += 1; console.log(`${holds ? "ok" : "FAILED"} ${name}${detail ? ` ${detail}` : ""}`); };
for (const language of languages.split(",")) {
  const port = 6363, log = join(out, `requests-${language}.jsonl`);
  writeFileSync(log, ""); writeFileSync(`${log}.break`, "semio_hub_bim_component.core.wasm");
  const server = spawn(process.execPath, [join(import.meta.dir, "pages-server.mjs"), resolve(site), String(port), log, "40", "30"], { stdio: "ignore" });
  await Bun.sleep(1000);
  const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
  const page = await (await browser.newContext({ viewport: { width: 1200, height: 800 }, locale: language === "de" ? "de-DE" : "en-GB" })).newPage();
  await page.goto(`http://127.0.0.1:${port}/`, { waitUntil: "commit" });
  const bar = page.getByRole("progressbar").first(), values = [];
  await bar.waitFor({ timeout: 30000 });
  const alert = page.locator("#semio-loading [role=alert]");
  while (!(await alert.count()) && values.length < 600) { const now = await bar.getAttribute("aria-valuenow"); if (now !== null && values.at(-1) !== Number(now)) { values.push(Number(now)); if (values.length === 8) await page.screenshot({ path: join(out, `loading-${language}.png`) }); } await page.waitForTimeout(100); }
  check(`${language}: progress with numbers`, values.length > 5 && values.every((value, index) => index === 0 || value >= values[index - 1]), values.join(" "));
  await page.screenshot({ path: join(out, `broken-${language}.png`) });
  const said = (await alert.innerText()).replaceAll("\n", " | ");
  check(`${language}: the broken line is said`, (language === "de" ? /Verbindung ist abgebrochen/u : /connection broke off/u).test(said), said);
  await alert.getByRole("button").press("Enter");
  await page.waitForSelector("[data-semio-os-ready]", { state: "attached", timeout: 120000 });
  await page.waitForTimeout(3000);
  check(`${language}: the editor follows and the bar leaves`, (await page.locator("#semio-loading").count()) === 0 && (await page.locator("canvas").count()) > 0);
  await page.screenshot({ path: join(out, `ready-${language}.png`) });
  await browser.close(); server.kill(); rmSync(`${log}.break`, { force: true });
}
process.exit(failures ? 1 : 0);
