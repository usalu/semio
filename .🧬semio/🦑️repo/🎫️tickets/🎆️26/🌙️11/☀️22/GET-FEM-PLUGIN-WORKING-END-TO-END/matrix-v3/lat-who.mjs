import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url));
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
const probe = 'if(!globalThis.__latQuiet)console.log("LATWHO", turn.lane, new Error().stack.split("\n").slice(2,22).map(l=>decodeURIComponent(l).replace(/.*[/](.{0,44}[/][^/]+:\d+):\d+.*/,"$1")).join(" < "));';
await x.page.route(/turn-scheduler/, async route => {
  const r = await route.fetch(); let t = await r.text(); const n = t.length;
  t = t.replace(/\n(\s*)enqueue\(actorId, turn\) \{/, (m) => m + probe);
  console.log("patched", t.length - n);
  const headers = { ...r.headers() }; delete headers["content-length"]; delete headers["content-encoding"];
  await route.fulfill({ status: r.status(), headers, body: t });
});
const hits = [];
x.page.on("console", m => { if (m.text().startsWith("LATWHO")) hits.push(m.text()); });
try {
  console.log("boot", await x.boot(150000));
  await x.page.evaluate(() => { globalThis.__latQuiet = false; });
  hits.length = 0;
  await x.page.waitForTimeout(2500);
  console.log("hits", hits.length);
  for (const h of hits.slice(0, 6)) console.log(h.slice(0, 1800));
} catch (e) { console.log("ERR", e.stack.slice(0,300)); } finally { await browser.close(); }
