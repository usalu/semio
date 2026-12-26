/** ⏪️ An undo pressed while the edit before it is still on its way: names the zone twice, waits a moment after the second Enter and undoes; the first name has to come back.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {MOD, ready} from "./lib.ts";
import {blur, control, families, listed, pick} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "race", {count: 0});
page.on("console", (message: any) => {if (/warn|error/u.test(message.type()) && !/GL Driver|GPU stall/u.test(message.text())) console.log("RACE", message.type(), message.text().slice(0, 420));});
const said = () => page.evaluate(() => [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 200));
await page.goto(context.url); await ready(context); await page.waitForTimeout(4000);
const zone = async () => (await listed(context, families().find(entry => entry.family === "zones")!))[0]!;
await pick(context, (await zone()).key); const field = (await control(context, "zone.name.input"))!;
const rename = async (name: string) => {await field.fill(name); await field.press("Enter");};
let count = 0;
for (const pause of [0, 20, 50, 100, 150, 250]) {
  const base = `Base${++count}`; await rename(base); await page.waitForTimeout(3500); console.log("RACE base", (await zone()).text, "field", await field.inputValue(), "|", await said());
  await rename(`Edit${count}`); await page.waitForTimeout(pause); await blur(context); await page.keyboard.press(MOD + "+z"); await page.waitForTimeout(4000);
  const text = (await zone()).text; console.log("RACE", pause, text.startsWith(base) ? "ok" : "WRONG", text);
}
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 400));
await browser.close(); server.close(); process.exit(0);
