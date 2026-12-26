/** 👉️ Whether a click on a zone in the artifact tree reaches the inspector while another window is in front, before and after a run.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, panel, ready} from "./lib.ts";
import {annual, results} from "./files.ts";
import {ARTIFACT, activate, families, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "select", {count: 0});
page.on("console", (message: any) => {if (/warn|error/u.test(message.type()) && !/GL Driver|GPU stall/u.test(message.text())) console.log("SELECT", message.type(), message.text().slice(0, 500));});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const zone = (await listed(context, families().find(entry => entry.family === "zones")!))[0]!;
await panel(context, "inspection");
const form = () => page.locator(`[id$="/${INSPECTOR}.actions.delete"]`).count(), state = () => page.evaluate(() => document.querySelector('[data-surface-id*="energy.model.3d"][data-selection-json]')?.getAttribute("data-selection-json")?.slice(0, 160));
const clicks = async (label: string) => {
  await activate(context, ARTIFACT, `${ARTIFACT}.site.row`); await page.waitForTimeout(1500);
  for (const turn of [1, 2]) {const clicked = await activate(context, ARTIFACT, zone.key); let took = -1; for (let step = 0; step < 40; step++) {if (await form()) {took = step * 100; break;} await page.waitForTimeout(100);} console.log("SELECT", label, "click", turn, clicked, took, (await state())?.slice(0, 120)); if (took >= 0) break;}
};
const tab = (name: RegExp) => page.getByRole("tab", {name}).first().click().then(() => page.waitForTimeout(800));
await clicks("model in front"); await tab(/^Results$/u); await clicks("results in front"); await tab(/^Model$/u); await clicks("model again");
console.log("SELECT run", await annual(context)); await clicks("after run, model"); await results(context); await clicks("after run, results"); await tab(/^Model$/u); await clicks("after run, model again");
await browser.close(); server.close(); process.exit(0);
