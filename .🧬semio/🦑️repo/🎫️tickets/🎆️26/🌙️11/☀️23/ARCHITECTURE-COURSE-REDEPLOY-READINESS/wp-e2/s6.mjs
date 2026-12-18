import { createRequire } from "node:module";
import { join } from "node:path";
const root = "/Users/ueli/Documents/semio";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const [w=375,h=812]=(process.argv[2]??"375x812").split("x").map(Number);
const b = await chromium.launch({ channel: "chromium" });
const c = await b.newContext({ viewport: { width: w, height: h }, hasTouch: true, isMobile: w<500, userAgent: w<500?UA:undefined, locale: "de-DE" });
const p = await c.newPage();
await p.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
const cm='[data-slot="introduction-coachmark"]';
await p.waitForSelector(cm+"[data-ready]");
for (let i=1;i<=6;i++){ await p.waitForTimeout(1500);
 const r = await p.evaluate((cm)=>{const R=e=>{const r=e.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom].map(Math.round)};const box=document.querySelector(cm);return {box:R(box),mode:box.dataset.mode,t:[...document.querySelectorAll('[data-introduced="true"]')].map(e=>[e.tagName,e.className.toString().slice(0,30),R(e)]) }},cm);
 console.log(i,JSON.stringify(r));
 if(i<6) await p.locator(cm+' button[data-kind="primary"]').click(); }
await p.screenshot({path:"../🗑️generated/wp-e2/s6.png"});
await b.close();
