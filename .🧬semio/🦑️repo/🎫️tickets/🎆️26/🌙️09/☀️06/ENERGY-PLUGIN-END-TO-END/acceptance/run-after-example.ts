/** ▶️ The run as the suite starts it, after loading an example from the navbar: what holds the focus, the open lists and a picture at each step.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, ready, start, weather} from "./lib.ts";
import {fresh, results} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "run-after-example", {count: 0});
const say = async (step: string) => {
  console.log("STEP", step, JSON.stringify(await page.evaluate(() => ({focus: `${document.activeElement?.tagName} ${document.activeElement?.id ?? ""} ${document.activeElement?.getAttribute("role") ?? ""}`, lists: document.querySelectorAll('[role="listbox"]').length, run: document.body.innerText.match(/(Running|Finalized|Aborted|No energy simulation run)[^\n]*/u)?.[0] ?? ""}))));
  await page.screenshot({path: join(work!, step + ".png")});
};
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(3000);
console.log("STEP fresh", await fresh(context));
await say("fresh");
console.log("STEP example", await example(context, /bestest[ -]?600\b/iu));
console.log("STEP results tab", await results(context));
await say("results-tab");
await page.waitForTimeout(2000);
await say("loaded");
console.log("STEP weather", await weather(context));
await say("weather");
await start(context);
await page.waitForTimeout(12_000);
await say("started");
console.log("ERRORS", JSON.stringify(context.errors.slice(0, 4)));
await browser.close();
server.close();
