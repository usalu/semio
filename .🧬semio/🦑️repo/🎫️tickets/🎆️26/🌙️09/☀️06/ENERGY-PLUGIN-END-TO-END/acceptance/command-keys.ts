/** ⌨️ Where the focus goes when a command is picked by the search with the keyboard only, and how many Tab presses its first field and the results tab are away.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {MOD, ready} from "./lib.ts";
import {focused} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "command", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const at = async () => {const one = await focused(context); return one && `${one.tag} ${one.role} #${one.id.slice(-60)} "${one.label.slice(0, 50)}"`;};
await page.keyboard.press(MOD + "+p"); await page.waitForTimeout(600); console.log("CMD search", await at());
await page.keyboard.type("Draw zone by values"); await page.waitForTimeout(600); await page.screenshot({path: work + "/command-search.png"});
await page.keyboard.press("Enter"); await page.waitForTimeout(1200); console.log("CMD picked", await at()); await page.screenshot({path: work + "/command-picked.png"});
const order: string[] = []; let field = -1;
for (let step = 1; step <= 260; step++) {await page.keyboard.press("Tab"); const now = await at() ?? "body"; order.push(now); if (/INPUT/u.test(now) && /Zone name|Footprint/u.test(now)) {field = step; break;}}
console.log("CMD first field after", field, "tabs; first stops", JSON.stringify(order.slice(0, 8)), "last", JSON.stringify(order.slice(-3)));
let results = -1; await page.keyboard.press("Escape"); await page.waitForTimeout(500); console.log("CMD after escape", await at());
for (let step = 1; step <= 260; step++) {await page.keyboard.press("Tab"); const now = await at() ?? "body"; if (/ tab /u.test(now) && /Results/u.test(now)) {results = step; break;}}
console.log("CMD results tab after", results, "tabs", await at());
await browser.close(); server.close(); process.exit(0);
