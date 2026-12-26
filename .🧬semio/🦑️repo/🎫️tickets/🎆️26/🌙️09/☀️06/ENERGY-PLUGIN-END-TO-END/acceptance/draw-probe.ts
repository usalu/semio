/** ✏️ Two drawing cases on their own: an outline that crosses itself, and the vertices of a wall after a window was drawn on it.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, INSPECTION, ready} from "./lib.ts";
import {camera, command, control, deselect, families, host, listed, pick, preview, project, type V} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "draw", {count: 0});
page.on("console", (message: any) => {if (/warn|error/u.test(message.type()) && !/GL Driver|GPU stall/u.test(message.text())) console.log("DRAW", message.type(), message.text().slice(0, 500));});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await example(context, /bestest[ -]?600\b/iu); await page.waitForTimeout(4000); await deselect(context);
const notes = () => page.evaluate(() => [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 260));
const screen = async (point: V) => project(await camera(context), (await host(context).boundingBox())!, point);
const box = (await host(context).boundingBox())!; await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); for (let turn = 0; turn < 4; turn++) {await page.mouse.wheel(0, 480); await page.waitForTimeout(700);}
console.log("DRAW object", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("*")].filter(node => [...node.childNodes].some(child => child.nodeType === 3 && /object Object/u.test(child.textContent ?? ""))).map(node => ({html: node.outerHTML.slice(0, 260), parent: node.parentElement?.outerHTML.slice(0, 200), box: node.getBoundingClientRect().toJSON()})).slice(0, 2))));
const arm = async (key: string) => {await host(context).evaluate((element: HTMLElement) => element.focus()); await page.keyboard.press(key); await page.waitForTimeout(800);};
await arm("z");
for (const point of [[15, 0, 0], [17, 2, 0], [17, 0, 0], [15, 2, 0], [15, 0, 0]] as V[]) {
  const [x, y] = await screen(point); await page.mouse.move(x, y, {steps: 4}); await page.waitForTimeout(700); await page.mouse.down(); await page.mouse.up(); await page.waitForTimeout(900);
  console.log("DRAW tap", point.join(), Math.round(x), Math.round(y), (await preview(context)).map(mark => mark.kind).join(), "|", await notes());
}
await page.waitForTimeout(1500); console.log("DRAW after", await notes(), "| self:", await page.evaluate(() => /crosses or touches itself/u.test(document.body.innerText))); await page.screenshot({path: work + "/draw-crossing.png"});
await page.keyboard.press("Enter"); await page.waitForTimeout(1500); console.log("DRAW enter", await notes(), "| self:", await page.evaluate(() => /crosses or touches itself/u.test(document.body.innerText))); await page.keyboard.press("Escape"); await arm("v");
const rows = (id: string) => listed(context, families().find(entry => entry.family === id)!);
const wall = (await rows("surfaces")).find(row => /East Wall/u.test(row.text))!; const look = async (when: string) => {const field = await control(context, "surface.vertices.input"); console.log("DRAW ring", when, await field?.inputValue().catch(String), "|", (await page.evaluate((id: string) => (document.querySelector(`[id="${id}"]`) as HTMLElement | null)?.innerText.slice(0, 160), INSPECTION).catch(String)));};
await pick(context, wall.key); await look("before"); await command(context, "add-window", {width: "1", height: "1", sill: "1"}); await page.waitForTimeout(2000); await pick(context, wall.key); await look("after a window"); const zone = (await rows("zones"))[0]!; await pick(context, zone.key); await arm("v"); await pick(context, wall.key); await look("after zone and tool"); await page.waitForTimeout(1500); await look("later"); console.log("DRAW selected", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[aria-selected="true"]')].map(node => node.id.slice(-50))))); await page.screenshot({path: work + "/draw-ring.png"});
await browser.close(); server.close(); process.exit(0);
