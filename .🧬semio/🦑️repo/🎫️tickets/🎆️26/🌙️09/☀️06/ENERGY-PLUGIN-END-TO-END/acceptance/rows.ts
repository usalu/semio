/** 🌳️ The rows of the artifact panel as the selection helper sees them: id, row kind and label.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ARTIFACT, click, labels, panel, ready} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "rows", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(5000);
await panel(context, "artifact");
console.log("ROWS", JSON.stringify(await page.evaluate((prefix: string) => [...document.querySelectorAll(`[id^="${prefix}"]`)].slice(0, 16).map(element => [element.id.slice(prefix.length), element.getAttribute("data-tree-row-kind"), element.getAttribute("role"), (element.querySelector('[data-slot="tree-label"]')?.textContent ?? "").trim()]), ARTIFACT)));
console.log("LABELS", JSON.stringify((await labels(context, ARTIFACT)).filter(row => /zone/iu.test(row.text))));
for (const candidate of (await labels(context, ARTIFACT)).filter(row => /zone/iu.test(row.text))) {
  console.log("CLICK", candidate.text, await click(context, candidate.id), await page.locator(`[id="${candidate.id}"]`).first().getAttribute("aria-expanded"));
  await panel(context, "inspection");
  await page.waitForTimeout(3000);
  console.log("FORM", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[id*="energy-model-inspection."]')].map(element => element.id.split("/").pop()).filter(id => !/summary|problems/u.test(id!)).slice(0, 14))));
}
await browser.close();
server.close();
