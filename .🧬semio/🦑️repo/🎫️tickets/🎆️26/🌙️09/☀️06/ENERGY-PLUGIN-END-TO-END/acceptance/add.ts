/** ➕️ One click on an inspector add row: the document summary and the page's messages before and after.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> [family] */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, ready} from "./lib.ts";
import {activate, deselect, open} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path)), family = process.argv[4] ?? "zones";
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "add", {count: 0});
page.on("worker", (worker: any) => worker.on("console", (message: any) => {if (!/TRACE/u.test(message.text())) console.log(`[worker ${message.type()}] ${message.text().slice(0, 500)}`);}));
page.on("console", (message: any) => console.log(`[page ${message.type()}] ${message.text().slice(0, 500)}`));
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(3000);
const summary = () => page.evaluate(() => [...document.querySelectorAll('[id^="panel:framework.panel.inspection/energy-model-inspection.summary."]')].map(element => (element.textContent ?? "").trim()).join(" | "));
await deselect(context);
await open(context, INSPECTOR, "add");
console.log("BEFORE", await summary());
console.log("CLICKED", await activate(context, INSPECTOR, `${INSPECTOR}.add.${family}`));
for (const wait of [2, 8, 20]) {
  await page.waitForTimeout(wait * 1000);
  console.log(`AFTER ${wait}s`, await summary());
}
await page.screenshot({path: join(work!, "add.png")});
await browser.close();
server.close();
