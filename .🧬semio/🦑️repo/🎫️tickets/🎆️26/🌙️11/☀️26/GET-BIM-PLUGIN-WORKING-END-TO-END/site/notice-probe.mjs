/** 📣️ Notices and stored walls of a typed chain of three points, by the gap between the keys; LINE_TURNS=1 substitutes into the served script that line actions take turns like stale reruns. usage from the repository root: bun notice-probe.mjs <url> <folder>. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { readHouse } from "./ifc-walls.mjs";

const [url, out] = process.argv.slice(2), folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const name of process.argv.slice(4).map(Number)) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
  let substituted = 0;
  if (process.env.LINE_TURNS === "1") await context.route(/\.js(\?|$)/u, async (route) => {
    const reply = await route.fetch(), text = await reply.text();
    const body = text.replace(/=([\w$]+)===0\?void 0:await ([\w$]+)\(([\w$]+)\);(let [\w$]+,[\w$]+=!1;try\{[\w$]+=[\w$]+\?\.taskTitle===void 0\?void 0:[\w$]+\(\{title:[\w$]+\.taskTitle,actionId:([\w$]+)\.commandAddress)/gu, (_, attempt, enter, session, rest, action) => { substituted += 1; return `=${attempt}===0&&!/^engagement(Input|Submit|PossibleSelect)$/.test(${action}.action)?void 0:await ${enter}(${session});${rest}`; });
    await route.fulfill({ response: reply, body });
  });
  const page = await context.newPage(), driver = createDriver(page, url, folder, "en"), logged = []; page.setDefaultTimeout(10000);
  try {
    await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
    await driver.focus("plan"); await driver.arm("w"); await page.waitForTimeout(1000);
    page.on("console", (line) => logged.push(`${line.type()} ${line.text().slice(0, 240)}`));
    const raw = page.keyboard.type.bind(page.keyboard); page.keyboard.type = (text) => raw(text, { delay: name }); let shown = 0;
    const seen = []; for (const point of ["0,-3", "4<0", "2<90"]) { await driver.enter(point); await page.waitForTimeout(400); seen.push((await page.getByText(/changed while/u).count()) > 0); await page.waitForTimeout(9000); }
    shown = JSON.stringify(seen);
    page.keyboard.type = raw;
    await driver.idle();
    const house = readHouse((await driver.download(`${name}.ifc`, () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString("utf8"));
    console.log(`substituted ${substituted}, key gap ${name} ms: notices ${shown}, walls ${Object.keys(house.walls).length} (4 before), logged ${JSON.stringify([...new Set(logged)].filter((line) => /stale|fault|refus|reject|changed|rerun/iu.test(line)).slice(0, 8))}, ${logged.length} lines in all`);
  } catch (error) { console.log(`${name}: stopped ${String(error.message).split("\n")[0]}`); await page.screenshot({ path: resolve(folder, `stopped-${name}.png`) }).catch(() => {}); }
  await context.close();
}
await browser.close();
