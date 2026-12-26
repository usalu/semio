/** 📂️ Opens two files one after the other in one page, with and without the artifact panel open.
 * usage: bun <this file> <exported folder> <work folder> <first file> <second file> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {panel, ready} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work, first, second] = process.argv.slice(2, 6).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "twice", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const name = () => page.evaluate(() => document.body.innerText.match(/Name: [^\n]+/u)?.[0]);
const openByHand = async (label: string, file: string) => {
  await page.getByText("File", {exact: true}).first().click(); await page.waitForTimeout(700); await page.screenshot({path: `${work}/twice-${label}.png`});
  const entries = await page.getByRole("menuitem").allInnerTexts(); const chooser = page.waitForEvent("filechooser", {timeout: 8000}).catch(() => null);
  const clicked = await page.getByRole("menuitem", {name: /Open File/u}).first().click({timeout: 5000}).then(() => true, (error: Error) => error.message.replace(/\s+/gu, " ").slice(0, 700));
  const picked = await chooser; if (picked) await picked.setFiles(file); else await page.keyboard.press("Escape");
  await page.waitForTimeout(6000); console.log("TWICE", label, clicked, Boolean(picked), await name(), JSON.stringify(entries.slice(0, 14)));
};
await openByHand("first", first!); await openByHand("second", second!); await panel(context, "artifact"); await openByHand("with-panel", first!);
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 400));
await browser.close(); server.close(); process.exit(0);
