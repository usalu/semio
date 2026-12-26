/** 🏁️ What the page says over time after a finished run is finalized by its shortcut, and how long an edit takes meanwhile.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {MOD, ready} from "./lib.ts";
import {annual} from "./files.ts";
import {blur, command} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "finalize", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const watch = async (label: string, milliseconds: number) => {
  const began = performance.now(); let last = "";
  while (performance.now() - began < milliseconds) {
    const now: string = await page.evaluate(() => (document.body.innerText.match(/Running · [^\n]+|Finaliz[^\n]*|Zones: \d+|[^\n]*(?:pending|waiting|Unsaved|Publishing)[^\n]*/gu) ?? []).join(" | ") + " || " + [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 200));
    if (now !== last) {console.log("FINAL", label, Math.round(performance.now() - began), now.slice(0, 400)); last = now;}
    await page.waitForTimeout(150);
  }
};
console.log("FINAL annual", await annual(context)); await watch("rest", 3000);
await blur(context);
if (process.argv[4] !== "plain") await page.keyboard.press(MOD + "+Shift+Enter");
await page.waitForTimeout(1500); await page.screenshot({path: work + "/final-1.png"});
const began = performance.now(); console.log("FINAL drawn", await command(context, "draw-zone", {x: "20", y: "0", width: "3", depth: "3", height: "3", name: "Late"}), Math.round(performance.now() - began));
await watch("after", 45_000); await page.screenshot({path: work + "/final-2.png"});
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
