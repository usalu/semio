/** ✏️ Whether editing and deleting existing entities work on a served export, with the page's messages.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {panel, ready} from "./lib.ts";
import {ARTIFACT, control, deselect, entries, pick} from "./model.ts";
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
/** ✏️ One field edit of the site, one of an existing zone, and one delete of an existing window, each with the value before and after. */
const value = async (key: string) => {const element = await control(context, key); return element ? await element.inputValue().catch(() => "?") : "no control";};
const set = async (key: string, next: string) => {const element = await control(context, key); if (!element) return; await element.fill(next); await element.press("Enter"); await page.waitForTimeout(6000);};
const rowOf = async (pattern: RegExp) => (await entries(context, ARTIFACT)).find(row => pattern.test(row.text));
await deselect(context);
console.log("SITE before", await value("site.latitude.input"));
await set("site.latitude.input", "48");
console.log("SITE after", await value("site.latitude.input"));
await panel(context, "artifact");
for (const [name, pattern, key] of [["ZONE", /^Zone . 129/u, "zone.name.input"], ["WINDOW", /South Window East/u, ""]] as const) {
  const row = await rowOf(pattern);
  console.log(name, "row", row?.key ?? "none");
  if (!row) continue;
  console.log(name, "picked", await pick(context, row.key));
  if (key) {console.log(name, "before", await value(key)); await set(key, "Renamed"); console.log(name, "after", await value(key));}
  else {const remove = await control(context, "actions.delete"); if (remove) {await remove.click(); await page.waitForTimeout(6000);} console.log(name, "still there", Boolean(await rowOf(pattern)));}
}
await page.screenshot({path: join(work!, "edit.png")});
await browser.close();
server.close();
