/** ⌛️ Whether a zone can be renamed after a whole-year run and the results then say that they are outdated.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, shows, text} from "./lib.ts";
import {annual, results} from "./files.ts";
import {control, families, listed, pick} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "outdated", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const say = async (label: string) => {console.log("OUTDATED", label, JSON.stringify((await text(context)).match(/[^\n]*(?:utdated|OUTDATED)[^\n]*/gu))); await page.screenshot({path: `${work}/outdated-${label}.png`});};
console.log("OUTDATED run", await annual(context), await results(context)); await say("run");
const zone = (await listed(context, families().find(entry => entry.family === "zones")!))[0];
console.log("OUTDATED zone", zone?.key, zone && await pick(context, zone.key)); await say("picked");
const name = await control(context, "zone.name.input"); console.log("OUTDATED field", Boolean(name));
await name?.fill("Changed after run"); await name?.press("Enter"); await page.waitForTimeout(3000); await results(context);
console.log("OUTDATED banner", await shows(context, /outdated/iu, 10_000)); await say("renamed");
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
