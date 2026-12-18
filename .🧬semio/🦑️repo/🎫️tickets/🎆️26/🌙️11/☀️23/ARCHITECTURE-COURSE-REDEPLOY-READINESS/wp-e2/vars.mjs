import { createRequire } from "node:module";
import { join } from "node:path";
const root = "/Users/ueli/Documents/semio";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const b = await chromium.launch({ channel: "chromium" });
for (const scheme of ["light","dark"]) {
const c = await b.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: scheme });
await c.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
const p = await c.newPage();
await p.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
await p.waitForSelector("#course-main, [data-course-grid]");
console.log(scheme, JSON.stringify(await p.evaluate(() => { const s = getComputedStyle(document.querySelector(".course-app")||document.body); return Object.fromEntries(["--border-normal-color","--active-base","--foreground","--muted-foreground","--panel","--dialog","--menu","--base","--ui-spacing","--text-base","--text-sm","--text-xs","--hover-interactive-fill","--layout-touch-min","--course-touch","--course-pad"].map(k=>[k,s.getPropertyValue(k).trim()])); })));
}
await b.close();
