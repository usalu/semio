/** 📷️ Four first visits of an exported site and their reloads show the model alike (after BIM's site/first-visit.mjs): the eight cameras are equal and each
 * picture of the 3d window is kept to look at.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until} from "./lib.ts";
import {camera, host} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2).map(path => resolve(path)), failed = {count: 0};
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const cameras: string[] = [];
for (let run = 1; run <= 4; run++) {
  const session = await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"}), page = await session.newPage();
  const context = siteContext(page, url + "?plugin=energy", work!, "first-visit", failed);
  for (const visit of ["first", "again"]) {
    if (visit === "first") await page.goto(context.url); else await page.reload();
    if (!context.check(`${visit} ${run} ready`, await ready(context))) continue;
    await page.waitForTimeout(9000);
    const seen = await until(() => camera(context), 30_000, 500);
    if (!context.check(`${visit} ${run} shows the 3d window`, seen)) continue;
    cameras.push(JSON.stringify(seen!.value));
    await host(context).screenshot({path: join(work!, `${visit}-${run}.png`)});
  }
  context.check(`run ${run} console`, context.errors.length === 0, JSON.stringify(context.errors.slice(0, 3)));
  if (run === 4) context.check("eight visits frame the model alike", cameras.length === 8 && new Set(cameras).size === 1, `${new Set(cameras).size} different cameras of ${cameras.length}`);
  await session.close();
}
await browser.close();
server.close();
process.exit(failed.count ? 1 : 0);
