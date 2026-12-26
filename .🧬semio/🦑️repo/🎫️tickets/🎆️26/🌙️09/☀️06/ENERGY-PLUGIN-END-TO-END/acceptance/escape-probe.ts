/** ⎋️ What Escape and a crossing outline leave in the preview of the zone tool.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {camera, host, preview} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "camera", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(5000);
console.log("CAMERA", JSON.stringify(await camera(context)), JSON.stringify(await host(context).boundingBox()));
await host(context).evaluate((element: HTMLElement) => element.focus());
await page.keyboard.press("z");
await page.waitForTimeout(1200);
const marks = async (label: string) => console.log("MARKS", label, (await preview(context)).length, JSON.stringify(await page.evaluate(() => document.activeElement?.id || document.activeElement?.getAttribute("data-surface-id") || document.activeElement?.tagName)), (await page.evaluate(() => document.body.innerText)).match(/[^\n]*(crosses or touches|Click the corners)[^\n]*/u)?.[0]);
const tap = async (x: number, y: number) => {await page.mouse.move(x, y, {steps: 4}); await page.waitForTimeout(400); await page.mouse.down(); await page.mouse.up(); await page.waitForTimeout(600);};
await tap(150, 800); await marks("one point"); await tap(300, 900); await marks("two points");
await page.keyboard.press("Escape"); for (const pause of [200, 800, 2000]) {await page.waitForTimeout(pause); await marks(`${pause} ms after Escape`);}
await page.keyboard.press("z"); await page.waitForTimeout(1000); await marks("armed again");
for (const [x, y] of [[100, 750], [250, 900], [250, 750], [100, 900], [100, 750]]) await tap(x!, y!);
await marks("crossing"); await page.waitForTimeout(1500); await marks("crossing later"); await page.screenshot({path: work + "/crossing.png"});
await browser.close(); server.close(); process.exit(0);
