/** 📅️ What adding a schedule says when the schedule it needs is missing, and whether a daily schedule can be edited, undone and deleted.
 * usage: bun <this file> <exported folder> <work folder> [family,…: only adds these, in order] */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, example, ready} from "./lib.ts";
import {activate, control, deselect, families, listed, open, pick, undo} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "schedule", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
await example(context, /bestest[ -]?600\b/iu); await page.waitForTimeout(3000);
const family = (id: string) => families().find(entry => entry.family === id)!;
const rows = async (id: string) => (await listed(context, family(id))).map(row => row.text);
const add = async (id: string) => {
  await deselect(context); await open(context, INSPECTOR, "add");
  const row = page.locator(`[id$="/${INSPECTOR}.add.${id}"]`).first();
  console.log("SCHEDULE row", id, JSON.stringify(await row.evaluate((node: Element) => ({text: node.textContent, title: node.getAttribute("title"), disabled: node.getAttribute("aria-disabled")})).catch(() => null)));
  const pressed = await activate(context, INSPECTOR, `${INSPECTOR}.add.${id}`); await page.waitForTimeout(Number(process.argv[5] ?? 2500));
  console.log("SCHEDULE add", id, pressed, JSON.stringify(await rows(id)), "|", await page.evaluate(() => [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 300)));
  await page.screenshot({path: `${work}/schedule-${id}.png`});
};
if (process.argv[4]) {for (const id of process.argv[4].split(",")) await add(id); console.log("ERRORS", JSON.stringify(context.errors).slice(0, 900)); await browser.close(); server.close(); process.exit(0);}
await add("weekly"); await add("annual"); await add("daily");
const daily = (await listed(context, family("daily")))[0];
if (daily) {
  console.log("SCHEDULE picks", await pick(context, daily.key));
  for (let second = 0; second < 6; second++) {const remove = await control(context, "actions.delete"); console.log("SCHEDULE delete button", second, Boolean(remove)); if (remove) {await remove.click(); break;} await page.waitForTimeout(1000);}
  await page.waitForTimeout(1500); await page.screenshot({path: work + "/schedule-delete.png"});
  console.log("SCHEDULE after delete", JSON.stringify(await rows("daily"))); await undo(context); await page.waitForTimeout(1500); console.log("SCHEDULE after undo", JSON.stringify(await rows("daily")));
}
await add("weekly"); await add("annual");
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 900));
await browser.close(); server.close(); process.exit(0);
