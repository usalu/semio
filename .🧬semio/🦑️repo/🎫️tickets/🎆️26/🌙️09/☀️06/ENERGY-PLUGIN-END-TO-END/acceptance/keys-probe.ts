/** ⌨️ What arrow keys and modifier selection do in the example picker and the artifact tree: focus, active descendant and selected rows after every key.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {MOD, panel, ready} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "keys", {count: 0});
page.on("console", (message: any) => {if (/warn|error/u.test(message.type()) && !/GL Driver|GPU stall/u.test(message.text())) console.log("KEYS", message.type(), message.text().slice(0, 400));});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const at = () => page.evaluate(() => {
  const focus = document.activeElement as HTMLElement | null, active = focus?.getAttribute("aria-activedescendant"), node = active ? document.getElementById(active) : null;
  const marked = [...document.querySelectorAll('[role="option"][data-highlighted],[role="option"][data-active],[role="option"][aria-selected="true"]')].map(row => row.textContent?.slice(0, 30));
  const chosen = [...document.querySelectorAll('[id^="panel:framework.panel.artifact/"][aria-selected="true"],[id^="panel:framework.panel.artifact/"][data-selected="true"]')].map(row => row.textContent?.slice(0, 30));
  return JSON.stringify({role: focus?.getAttribute("role"), focus: `${focus?.tagName}#${focus?.id.slice(-50)}`, text: focus?.textContent?.slice(0, 30), active: active?.slice(-40), activeText: node?.textContent?.slice(0, 30), marked, chosen});
});
const key = async (name: string, wait = 350) => {await page.keyboard.press(name); await page.waitForTimeout(wait); console.log("KEYS", name, await at());};
await page.locator('[id="playground.navbar.fixture"]').focus(); for (const name of ["Enter", "ArrowDown", "ArrowDown", "ArrowDown", "Enter"]) await key(name, 700);
await page.waitForTimeout(3000); console.log("KEYS example", await page.evaluate(() => document.body.innerText.match(/Name: [^\n]+/u)?.[0]));
await panel(context, "artifact"); await page.locator('[id^="panel:framework.panel.artifact/"][role="button"], [id^="panel:framework.panel.artifact/"][tabindex="0"]').first().focus(); console.log("KEYS tree", await at());
for (const name of ["Tab", "ArrowDown", "ArrowDown", "Space", "Shift+ArrowDown", "Shift+ArrowDown", "Shift+ArrowDown", "Control+ArrowDown", "Control+Space"]) await key(name, 900);
await page.screenshot({path: work + "/keys.png"});
const walls = await page.evaluate(() => [...document.querySelectorAll('[id^="panel:framework.panel.artifact/"]')].filter(row => /Wall/u.test(row.textContent ?? "") && !row.querySelector('[id^="panel:"]')).map(row => row.id).slice(0, 2));
console.log("KEYS walls", JSON.stringify(walls));
if (walls.length === 2) {await page.locator(`[id="${walls[0]}"]`).click(); await page.waitForTimeout(900); console.log("KEYS click", await at()); await page.locator(`[id="${walls[1]}"]`).click({modifiers: [MOD]}); await page.waitForTimeout(1200); console.log("KEYS mod click", await at()); await panel(context, "inspection"); console.log("KEYS inspector", await page.evaluate(() => document.body.innerText.match(/[^\n]*selected[^\n]*/giu)?.slice(0, 5))); await page.screenshot({path: work + "/keys-two.png"});}
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 400));
await browser.close(); server.close(); process.exit(0);
