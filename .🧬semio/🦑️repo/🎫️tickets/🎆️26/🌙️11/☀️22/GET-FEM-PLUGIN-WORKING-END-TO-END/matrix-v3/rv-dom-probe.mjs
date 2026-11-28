import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { APPS } from "./apps.mjs";
import { Ctx, sleep } from "./lib.mjs";
const out = process.argv[2]; mkdirSync(`${out}/shots`, { recursive: true });
const browser = await chromium.launch({ headless: true });
const x = new Ctx(APPS["3d"], browser, { out, shots: `${out}/shots` }); await x.init(); await x.boot(240000);
await x.page.mouse.move(...x.app.resultsHover); await sleep(500);
console.log(JSON.stringify(await x.page.evaluate(([px, py]) => {
  const chain = []; let e = document.elementFromPoint(px, py);
  while (e && chain.length < 25) { chain.push(e.tagName + "#" + e.id + "." + String(e.className).slice(0, 30) + " " + [...e.attributes].filter(a => /data-(window|slot|level|surface)/.test(a.name)).map(a => a.name + "=" + a.value).join(" ")); e = e.parentElement; }
  return { chain, wins: [...document.querySelectorAll("[data-window-id],[data-window-instance-id]")].map(e => e.tagName + " " + [...e.attributes].filter(a => /data-window/.test(a.name)).map(a => a.name + "=" + a.value).join(" ")) };
}, x.app.resultsHover), null, 1));
await browser.close();
