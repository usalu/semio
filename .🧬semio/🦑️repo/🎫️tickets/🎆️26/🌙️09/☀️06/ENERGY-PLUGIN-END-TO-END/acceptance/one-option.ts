/** 🔽️ A reference field with one possible target: opens it, leaves it with Escape and looks whether the entity stays selected and can be deleted.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, INSPECTOR, ready} from "./lib.ts";
import {activate, control, deselect, families, listed, open, pick} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "one", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await example(context, /bestest[ -]?600\b/iu); await page.waitForTimeout(3000);
const add = async (id: string) => {await deselect(context); await open(context, INSPECTOR, "add"); await activate(context, INSPECTOR, `${INSPECTOR}.add.${id}`); await page.waitForTimeout(2500); return (await listed(context, families().find(entry => entry.family === id)!)).at(-1)!;};
const look = async (when: string) => console.log("ONE", when, JSON.stringify({remove: Boolean(await control(context, "actions.delete")), lists: await page.getByRole("listbox").count(), options: await page.getByRole("option").allInnerTexts(), focus: await page.evaluate(() => document.activeElement?.id.slice(-70))}));
await add("daily"); const weekly = await add("weekly");
await pick(context, weekly.key); await look("picked");
await (await control(context, "entity.daily_schedule_ids.0.select"))!.click(); await page.waitForTimeout(500); await look("opened");
await page.keyboard.press("Escape"); await page.waitForTimeout(800); await look("escaped"); await page.screenshot({path: work + "/one-option.png"});
await pick(context, weekly.key); await page.waitForTimeout(800); await look("picked again"); await page.screenshot({path: work + "/one-option-again.png"});
await browser.close(); server.close(); process.exit(0);
