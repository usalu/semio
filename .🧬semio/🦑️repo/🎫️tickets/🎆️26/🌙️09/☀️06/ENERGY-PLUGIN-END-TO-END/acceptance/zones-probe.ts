/** 🌳️ The artifact tree rows of the zone section on a served export, with the first zone selected.
 * usage: bun <this file> <exported folder> <work folder> */
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {ARTIFACT, deselect, entries, families, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "zones", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(4000);
await deselect(context);
console.log("ZONES", JSON.stringify(await listed(context, families().find(entry => entry.family === "zones")!)));
for (const row of await entries(context, ARTIFACT)) console.log("ROW", JSON.stringify(row));
console.log("HTML", await page.evaluate(() => document.querySelector('[id$="zones␟1"]')?.outerHTML.slice(0, 1800)));
console.log("CATALOGUE", JSON.stringify(families().find(entry => entry.family === "zones")));
await page.screenshot({path: join(work!, "zones.png")});
await browser.close(); server.close(); process.exit(0);
