/** 🍔️ The entries of the file menu and the controls of the settings tab of a served export.
 * usage: repo tools exec --light bun -- <this file> <exported folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {click, ready} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const {server, url} = await serveStaticSite(resolve(process.argv[2]!)), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", "/tmp/menus-unused-" + process.pid, "menus", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(3000);
console.log("MENUS", await page.evaluate(() => [...document.querySelectorAll('[id^="ui.menuBar."]')].map(element => element.id).join()));
await click(context, "ui.menuBar.file");
await page.waitForTimeout(800);
console.log("FILE", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[role^="menuitem"]')].map(element => (element.textContent ?? "").trim()))));
await page.keyboard.press("Escape");
console.log("SETTINGSTAB", await page.evaluate(() => [...document.querySelectorAll('[id*="settings"]')].map(element => element.id).slice(0, 12).join()));
await page.getByText("Settings", {exact: true}).first().click();
await page.waitForTimeout(1500);
console.log("SETTINGS", await page.evaluate(() => [...document.querySelectorAll('[id*="settings"], [id*="language"]')].map(element => element.id).slice(0, 40).join("\n")));
console.log("LANG", await page.evaluate(() => [...document.querySelectorAll('[id*="anguage"], [id*="ocale"]')].map(element => element.id + "=" + element.tagName + " " + (element.textContent ?? "").slice(0, 60)).slice(0, 10).join(" ;; ")));
console.log("SELECTS", await page.evaluate(() => [...document.querySelectorAll('[role="combobox"], select')].map(element => element.id + "=" + (element.textContent ?? "").slice(0, 30)).join(" ;; ")));
await page.locator('button[id="framework.settings.language"]').first().click().catch(error => console.log("CLICKFAIL", String(error).split("\n").slice(0, 8).join(" / ")));
await page.waitForTimeout(800);
console.log("OPTIONS", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[role="option"]')].map(element => element.textContent))));
await browser.close();
server.close();
