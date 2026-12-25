/** 🔎️ The element ids of the inspector before and after unfolding its add section, and what a click on the zone add row changes.
 * usage: repo tools exec --light bun -- <this file> <exported folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, ready} from "./lib.ts";
import {open} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const {server, url} = await serveStaticSite(resolve(process.argv[2]!)), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", "/tmp/ids-unused-" + process.pid, "ids", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(3000);
const ids = () => page.evaluate(() => [...document.querySelectorAll("[id]")].map(element => element.id + (element.getAttribute("data-state") ? ` {${element.getAttribute("data-state")}}` : "")).filter(id => /inspection/u.test(id)));
await open(context, INSPECTOR, "add");
await page.waitForTimeout(1500);
console.log((await ids()).filter(id => /\.add|panel/u.test(id)).slice(0, 30).join("\n"));
const header = page.locator('[id="panel:framework.panel.inspection/energy-model-inspection.add"]').first();
console.log("HEADER", JSON.stringify(await header.boundingBox()), (await header.evaluate(element => element.outerHTML)).slice(0, 900));
const chevron = header.locator("button, svg, [data-slot]").first();
for (const [name, act] of [["click", () => header.click()], ["child", () => chevron.click()], ["enter", () => header.press("Enter")], ["right", () => header.press("ArrowRight")]] as const) {
  await act().catch(error => console.log(name, "failed", String(error).split("\n")[0]));
  await page.waitForTimeout(1500);
  console.log("AFTER", name, await header.getAttribute("data-state"), (await ids()).filter(id => /inspection\.add\./u.test(id)).length);
}
await browser.close();
server.close();
