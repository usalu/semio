import { join } from "node:path";
import { servePagesStatic } from "./serve-pages-static.ts";

/** 🧪️ Boots a built PDF site in headless Chromium, opens the two-page fixture and lists every script the session fetched.
 * Usage from the workspace root: `repo tools exec --light bun -- <this file> <site directory>`; holds no lock itself. */
const server = await servePagesStatic(process.argv[2]!, 6393);
process.env.PDF_PANE_URL = server.url.href;
process.env.PDF_JOURNEY_OUT = "lazy3d/proof";
const kit = await import("./journey-kit.ts");
await (await import("node:fs/promises")).mkdir(kit.out, { recursive: true });
const browser = await kit.chromium.launch({ args: kit.BROWSER_ARGS });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
  const requested: string[] = [];
  context.on("request", request => requested.push(decodeURIComponent(new URL(request.url()).pathname)));
  const session = await kit.session(browser, "en-US", "lazy3d", undefined, { context });
  const opened = await session.open(kit.fixture);
  await new Promise(resolve => setTimeout(resolve, 5_000));
  await session.shot("opened");
  const text = await session.page.evaluate(() => document.body.innerText);
  const scripts = [...new Set(requested.filter(path => /\.m?js$/u.test(path)))];
  const heavy = scripts.filter(path => /three|world-host|icon-host|icon-request|model\/|node-graph|flow-library/u.test(path));
  console.log(JSON.stringify({ opened, faults: session.faults, pages: text.match(/\b[12]\s*\/\s*2\b|Page [12] of 2/gu), scripts, heavy }, null, 1));
  await context.close();
} finally {
  await browser.close();
  server.stop(true);
}
process.exit(0);
