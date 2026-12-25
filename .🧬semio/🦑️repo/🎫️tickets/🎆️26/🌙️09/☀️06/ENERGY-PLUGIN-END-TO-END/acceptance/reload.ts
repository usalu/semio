/** 🔁️ The untouched example when the page is reloaded soon after its first load: the first artifact rows and a picture each time.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ARTIFACT, labels, panel, ready} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
for (const early of [0, 1500, 3000, 6000]) {
  const session = await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"}), page = await session.newPage();
  const context = siteContext(page, url + "?plugin=energy", work!, "reload", {count: 0});
  await page.goto(context.url);
  await ready(context);
  await page.waitForTimeout(early);
  await page.reload();
  await ready(context);
  await page.waitForTimeout(12_000);
  await panel(context, "artifact");
  console.log("LOAD", `reload ${early} ms after ready:`, JSON.stringify((await labels(context, ARTIFACT)).slice(0, 2).map(row => row.text)), context.errors.slice(0, 1).join().slice(0, 200));
  await page.screenshot({path: join(work!, `reload-${early}.png`)});
  await session.close();
}
await browser.close();
server.close();
