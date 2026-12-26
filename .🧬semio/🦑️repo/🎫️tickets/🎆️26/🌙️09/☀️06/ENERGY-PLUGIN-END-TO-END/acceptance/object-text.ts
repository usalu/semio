/** 🔎️ Finds every element whose text reads "[object Object]" after the page has settled, with its place in the page.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, ready} from "./lib.ts";
import {deselect, host} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "object", {count: 0});
const look = async (when: string) => console.log("OBJ", when, JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("*")].filter(node => /object Object/u.test(node.textContent ?? "") && ![...node.children].some(child => /object Object/u.test(child.textContent ?? ""))).map(node => {const path: string[] = []; for (let at: Element | null = node; at && path.length < 7; at = at.parentElement) path.push(`${at.tagName}#${at.id}.${String(at.className).slice(0, 40)}[${at.getAttribute("role") ?? ""}]${at.getAttribute("aria-label") ?? ""}`); return {text: node.textContent, path, box: node.getBoundingClientRect().toJSON()};}))));
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await look("ready"); await example(context, /bestest[ -]?600\b/iu); await page.waitForTimeout(3000); await look("example"); await deselect(context); await look("deselected"); const box = (await host(context).boundingBox())!; await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.waitForTimeout(900); await look("hovered"); await host(context).evaluate((element: HTMLElement) => element.focus()); await page.keyboard.press("z"); await page.waitForTimeout(900); await look("armed");
await browser.close(); server.close(); process.exit(0);
