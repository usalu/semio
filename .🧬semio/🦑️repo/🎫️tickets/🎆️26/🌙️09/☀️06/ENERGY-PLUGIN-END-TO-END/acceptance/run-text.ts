/** 📣️ Everything the simulation window says while a run goes and after it: the text of its rows at the start, each change, and the results view.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {MOD, ready, text} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "run-text", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(5000);
let seen = new Set((await text(context)).split("\n"));
const began = performance.now();
const news = async (label: string) => {
  const lines = (await text(context)).split("\n"), fresh = lines.filter(line => line.trim() && !seen.has(line));
  seen = new Set(lines);
  if (fresh.length) console.log(`SAYS ${((performance.now() - began) / 1000).toFixed(1)}s ${label} ${JSON.stringify(fresh.slice(0, 14))}`);
};
const watch = async (label: string, seconds: number) => {for (let step = 0; step < seconds * 2; step++) {await page.waitForTimeout(500); await news(label);}};
await page.keyboard.press(MOD + "+Enter");
await watch("run", 25);
await page.screenshot({path: join(work!, "done.png")});
const results = async (label: string) => {await page.getByText("Results", {exact: true}).first().click().catch(() => {}); await watch(label, 4); await page.screenshot({path: join(work!, label + ".png")}); await page.getByText("Model", {exact: true}).first().click().catch(() => {}); seen = new Set((await text(context)).split("\n"));};
await results("results-finished");
await page.keyboard.press(MOD + "+Enter");
await page.waitForTimeout(1500);
await page.keyboard.press(MOD + "+.");
await watch("cancel", 6);
await page.getByText("Results", {exact: true}).first().click().catch(() => {});
await watch("results", 5);
await page.screenshot({path: join(work!, "results.png")});
console.log("ERRORS", JSON.stringify(context.errors.slice(0, 5)));
await browser.close();
server.close();
