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
await page.waitForTimeout(4000);
for (const pause of [0, 5000]) {
  await page.waitForTimeout(pause);
  await page.getByText("File", {exact: true}).first().click();
  await page.waitForTimeout(800);
  console.log("MENU", pause, JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[role="menuitem"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean))));
  await page.screenshot({path: work + "/menu.png"});
  await page.keyboard.press("Escape");
}
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 900));
await browser.close(); server.close(); process.exit(0);
