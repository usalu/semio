/** 🎥️ The camera a served export reports, its canvas and the ground point the zone tool finds under a few page points.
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
for (const [x, y] of [[440, 500], [600, 850], [200, 850], [700, 700], [440, 930]]) {
  await page.keyboard.down("Alt");
  await page.mouse.move(x!, y!, {steps: 3});
  await page.keyboard.up("Alt");
  await page.waitForTimeout(900);
  console.log("GROUND", x, y, JSON.stringify((await preview(context)).find(mark => mark.kind === "point")?.position));
}
await browser.close(); server.close(); process.exit(0);
