/** 🇩🇪️ Each step of the switch to German as the suite takes it, with why a step fails.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {click, ready} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "german", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(3000);
const step = async (name: string, run: () => Promise<unknown>) => console.log("STEP", name, await run().then(value => "ok " + JSON.stringify(value ?? null), error => "FAILED " + String(error).split("\n").slice(0, 12).join(" / ")));
const trigger = page.locator('button[id="framework.settings.language"]').first();
await step("settings", () => click(context, "framework.settings"));
await step("general", () => click(context, "framework.settings.general"));
await step("headers", () => page.evaluate(() => [...document.querySelectorAll('[id*="framework.settings"][data-tree-row-kind="section"]')].map(element => `${element.id} ${element.getAttribute("data-state")}`)));
await step("app", () => page.locator('[data-tree-row-kind="section"][id*="framework.settings"]').filter({hasText: /^App$/iu}).first().click({timeout: 5000}));
await page.waitForTimeout(1000);
await step("visible", () => trigger.isVisible());
await step("open", () => trigger.click({timeout: 8000}));
await step("deutsch", () => page.getByRole("option", {name: /^(deutsch|german)$/iu}).first().click({timeout: 5000}));
await page.waitForTimeout(3000);
await step("html lang", () => page.evaluate(() => [document.documentElement.lang, document.title, document.body.innerText.replace(/\s+/gu, " ").slice(0, 400)]));
await page.screenshot({path: join(work!, "german.png")});
await browser.close();
server.close();
