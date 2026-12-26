/** 🐭️ How far the drawing preview trails the pointer, for single moves and for one second of steady movement.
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
for (let round = 0; round < 12; round++) {
  const x = 150 + round * 45, y = 860 - (round % 3) * 40, began = performance.now(), old = await host(context).getAttribute("data-engagement-preview-json");
  await page.mouse.move(x, y);
  let shown = -1;
  while (performance.now() - began < 4000) {if (await host(context).getAttribute("data-engagement-preview-json") !== old) {shown = performance.now() - began; break;} await page.waitForTimeout(8);}
  console.log("FOLLOW", round, Math.round(shown));
}
const began = performance.now();
for (let step = 0; step < 60; step++) {await page.mouse.move(200 + step * 8, 850); await page.waitForTimeout(16);}
const sent = performance.now(); let last = "", settled = sent;
while (performance.now() - sent < 6000) {const now = await host(context).getAttribute("data-engagement-preview-json"); if (now !== last) {last = now!; settled = performance.now();} await page.waitForTimeout(10);}
console.log("SWEEP", Math.round(sent - began), "ms of movement, preview settled", Math.round(settled - sent), "ms later");
await browser.close(); server.close(); process.exit(0);
