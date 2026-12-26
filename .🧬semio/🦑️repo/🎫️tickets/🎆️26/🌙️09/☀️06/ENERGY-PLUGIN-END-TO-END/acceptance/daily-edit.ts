/** 📅️ A daily schedule is edited, the edit undone, and then deleted or used by a new weekly schedule; says what the page shows after each step.
 * usage: bun <this file> <exported folder> <work folder> [undo|keep] */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {INSPECTOR, example, ready} from "./lib.ts";
import {activate, control, deselect, families, listed, open, pick, undo} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path)), way = process.argv[4] ?? "undo";
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "daily", {count: 0});
page.on("console", (message: any) => {if (/warn|error/u.test(message.type()) && !/GL Driver|GPU stall/u.test(message.text())) console.log("DAILY", message.type(), message.text().slice(0, 700));});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await example(context, /bestest[ -]?600\b/iu); await page.waitForTimeout(3000);
const rows = async (id: string) => (await listed(context, families().find(entry => entry.family === id)!));
const say = async (label: string) => {console.log("DAILY", label, JSON.stringify([(await rows("daily")).map(row => row.text), (await rows("weekly")).map(row => row.text)]), "|", await page.evaluate(() => [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 260)));};
const add = async (id: string) => {await deselect(context); await open(context, INSPECTOR, "add"); const pressed = await activate(context, INSPECTOR, `${INSPECTOR}.add.${id}`); await page.waitForTimeout(2000); await say(`add ${id} ${pressed}`);};
await add("daily"); const daily = (await rows("daily"))[0]!;
console.log("DAILY pick", await pick(context, daily.key));
const field = await control(context, "entity.limits_min.input"); await field?.fill("0.5"); await field?.press("Enter"); await page.waitForTimeout(2000);
console.log("DAILY limit", await (await control(context, "entity.limits_min.input"))?.inputValue()); await say("edited");
if (way === "undo") {await undo(context); await page.waitForTimeout(2000); console.log("DAILY limit", await (await control(context, "entity.limits_min.input"))?.inputValue()); await say("undone");}
console.log("DAILY pick again", await pick(context, daily.key), "delete button", Boolean(await control(context, "actions.delete"))); await page.screenshot({path: `${work}/daily-${way}.png`});
await add("weekly"); await page.screenshot({path: `${work}/weekly-${way}.png`});
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
