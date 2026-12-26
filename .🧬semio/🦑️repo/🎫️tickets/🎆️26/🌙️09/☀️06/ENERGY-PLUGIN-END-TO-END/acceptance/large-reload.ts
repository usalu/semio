/** 🏢️ Opens a document file and times what the zone table, the tree and an edit take.
 * usage: bun <this file> <exported folder> <work folder> <document file> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {openFile} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work, file] = process.argv.slice(2, 5).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "large", {count: 0});
page.on("console", (message: any) => {if (message.type() === "warning" && !/GL Driver/u.test(message.text())) console.log("WARNED", message.text().slice(0, 900));});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(3000);
const began = performance.now();
console.log("LARGE accepted", await openFile(context, file!), Math.round(performance.now() - began));
let last = "";
while (performance.now() - began < 7_000) {
  const now = await page.evaluate(() => document.body.innerText.match(/Zones: \d+|Zones \(\d+\)|Surfaces: \d+/gu)?.join(" ") + " | " + ([...document.querySelectorAll('[role="alert"],[role="status"],[data-slot*="toast"],[data-slot*="notice"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 300)));
  if (now !== last) {console.log("LARGE", Math.round(performance.now() - began), now); last = now;}
  await page.waitForTimeout(100);
}
const stored = () => page.evaluate(async () => {const names = await indexedDB.databases(); return JSON.stringify(names.map(entry => entry.name)).slice(0, 300);});
console.log("STORED", await stored());
for (const pause of [8000, 0]) {
  await page.waitForTimeout(pause);
  await page.reload(); await ready(context); const back = performance.now(); last = "";
  while (performance.now() - back < 12_000) {
    const now = await page.evaluate(() => document.body.innerText.match(/Zones: \d+|Surfaces: \d+/gu)?.join(" ") + " | " + document.querySelector('[id*="example"], [data-slot*="document"]')?.textContent + " | " + ([...document.querySelectorAll('[role="alert"],[role="status"],[data-slot*="toast"],[data-slot*="notice"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 300)));
    if (now !== last) {console.log("RELOADED", Math.round(performance.now() - back), now); last = now;}
    await page.waitForTimeout(100);
  }
}
await page.screenshot({path: work + "/large.png"});
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 900));
await browser.close(); server.close(); process.exit(0);
