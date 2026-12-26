/** 🔖️ Whether an opened file comes back after a reload with its edits, whether edits made after that return too, and whether an example chosen later is what the next load shows.
 * usage: bun <this file> <exported folder> <work folder> <document file> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, ready} from "./lib.ts";
import {openFile} from "./files.ts";
import {command} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work, file] = process.argv.slice(2, 5).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "kept", {count: 0});
const say = async (label: string) => console.log("KEPT", label, await page.evaluate(() => document.body.innerText.match(/Name: [^\n]+|Zones: \d+|Surfaces: \d+/gu)?.join(" ")));
const again = async (label: string) => {await page.waitForTimeout(6000); await page.reload(); await ready(context); await page.waitForTimeout(6000); await say(label);};
const draw = (x: string, name: string) => command(context, "draw-zone", {x, y: "0", width: "3", depth: "3", height: "3", name});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await say("start");
await openFile(context, file!); await page.waitForTimeout(5000); await say("opened");
console.log("KEPT drawn", await draw("40", "First")); await page.waitForTimeout(2000); await say("edited"); await again("edited, reloaded");
console.log("KEPT drawn", await draw("50", "Second")); await page.waitForTimeout(2000); await say("edited again"); await again("edited again, reloaded");
await example(context, /bestest[ -]?900\b/iu); await page.waitForTimeout(3000); await say("example chosen"); console.log("KEPT drawn", await draw("60", "OnExample")); await page.waitForTimeout(3000); await say("drawn on example"); await again("reloaded");
await page.screenshot({path: work + "/kept.png"});
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 900));
await browser.close(); server.close(); process.exit(0);
