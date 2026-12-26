/** 🏷️ Where the caption of the 3d window sits in the page, from the window host down, and what covers it.
 * usage: bun <this file> <exported folder> <work folder> <large document file> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {openFile} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work, file] = process.argv.slice(2, 5).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "caption", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await openFile(context, file!); await page.waitForTimeout(9000);
console.log(await page.evaluate(() => {
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); let text: Node | null = null;
  while ((text = walker.nextNode())) if (/^Large model/u.test(text.textContent ?? "")) break;
  const lines: string[] = [];
  for (let at = text?.parentElement ?? null; at && lines.length < 12; at = at.parentElement) {const box = at.getBoundingClientRect(); lines.push(`CAPTION ${at.tagName} slot=${at.dataset.slot} key=${at.dataset.uiNodeKey} edgeless=${at.dataset.windowContentLayout} [${[box.x, box.y, box.width, box.height].map(Math.round)}] margin=${getComputedStyle(at).marginTop} children=${at.children.length} class=${at.className.toString().slice(0, 90)}`);}
  const legend = text?.parentElement?.parentElement; if (legend) {const style = getComputedStyle(legend); lines.push(`CAPTION legend style=${legend.getAttribute("style")} padding=${style.paddingTop} deadline=${style.getPropertyValue("--window-content-dead-line")} scroll=${style.getPropertyValue("--window-chrome-scroll-clearance")} top=${style.getPropertyValue("--window-frame-top-clearance")} matches=${legend.matches('[data-slot="window-dead-line-scroll"][data-window-content-layout="edgeless"] > [data-ui-node-key] > :first-child:not(:last-child)')} surface=${legend.matches(":has([data-surface-id])")}`);}
  return lines.join("\n");
}));
await page.screenshot({path: work + "/caption.png", clip: {x: 0, y: 0, width: 900, height: 160}});
await browser.close(); server.close(); process.exit(0);
