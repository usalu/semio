/** 📷️ Four first visits of an exported site and their reloads show the model alike (after BIM's site/first-visit.mjs): the eight cameras are equal and each
 * picture of the 3d window is kept to look at.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until} from "./lib.ts";
import {host} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
import {readFirstVisitFrame} from "./first-visit-frame.ts";

const [folder, work] = process.argv.slice(2).map(path => resolve(path)), failed = {count: 0};
const {server, url} = await serveStaticSite(folder!);
const browser = await chromium.launch({headless: true, args}).catch(error => {server.close(); throw error;});
try {
  const cameras: string[] = [];
  for (let run = 1; run <= 4; run++) {
    const session = await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"}), page = await session.newPage();
    const context = siteContext(page, url + "?plugin=energy", work!, "first-visit", failed);
    for (const visit of ["first", "again"]) {
      const started = performance.now();
      if (visit === "first") await page.goto(context.url, {waitUntil: "domcontentloaded"});
      else await page.reload({waitUntil: "domcontentloaded"});
      if (!context.check(`${visit} ${run} ready`, await ready(context))) continue;
      const viewport = host(context);
      let previous: string | undefined, stableSince = 0;
      const seen = await until(async () => {
        const frame = await viewport.evaluate(readFirstVisitFrame, undefined, {timeout: 1000}).catch(() => null);
        const now = performance.now(), current = frame ? JSON.stringify(frame) : undefined;
        if (current !== previous) {previous = current; stableSince = now;}
        return frame && now - stableSince >= 750 ? frame : null;
      }, 30_000, 200);
      if (!context.check(`${visit} ${run} shows the 3d window`, seen)) continue;
      cameras.push(seen!.value.camera);
      context.measure(`${visit} ${run} model frame after navigation`, performance.now() - started);
      await viewport.screenshot({path: join(work!, `${visit}-${run}.png`)});
    }
    context.check(`run ${run} HTTP`, context.refused.length === 0, JSON.stringify(context.refused.slice(0, 3)));
    context.check(`run ${run} console`, context.errors.length === 0, JSON.stringify(context.errors.slice(0, 3)));
    if (run === 4) context.check("eight visits frame the model alike", cameras.length === 8 && new Set(cameras).size === 1, `${new Set(cameras).size} different cameras of ${cameras.length}`);
    await session.close();
  }
} finally {
  server.close();
  await browser.close();
}
process.exitCode = failed.count ? 1 : 0;
