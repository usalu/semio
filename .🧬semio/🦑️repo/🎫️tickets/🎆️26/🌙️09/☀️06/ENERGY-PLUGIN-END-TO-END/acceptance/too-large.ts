/** 🏙️ Opens an office of many zones and says whether it opens, whether the page stays usable (a small example, its 3d model), and what the next load shows.
 * usage: bun <this file> <exported folder> <work folder> <document file> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, ready} from "./lib.ts";
import {openFile} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work, file] = process.argv.slice(2, 5).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "too-large", {count: 0});
const see = () => page.evaluate(() => [document.body.innerText.match(/Zones: \d+|Surfaces: \d+/gu)?.join(" "), "bytes " + ["data-meshes-json", "data-instances-json"].map(name => document.querySelector(`[data-surface-id*="energy.model.3d"][${name}]`)?.getAttribute(name)?.length ?? 0).join("+") + " meshes " + (JSON.parse(document.querySelector('[data-surface-id*="energy.model.3d"][data-meshes-json]')?.getAttribute("data-meshes-json") ?? "[]").length), [...document.querySelectorAll('[role="alert"],[role="status"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 260)].join(" | "));
const watch = async (label: string, seconds: number) => {const began = performance.now(); let last = ""; while (performance.now() - began < seconds * 1000) {const now = await see(); if (now !== last) {console.log("SIZE", label, Math.round(performance.now() - began), now); last = now;} await page.waitForTimeout(250);}};
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
console.log("SIZE accepted", await openFile(context, file!)); await watch("opening", 45); await page.screenshot({path: work + "/too-large.png"}); console.log("SIZE notice", (await page.evaluate(() => document.body.innerText)).match(/Large model[^\n]*/u)?.[0]);
await page.reload(); console.log("SIZE ready", await ready(context)); await watch("reloaded", 20);
console.log("SIZE example", await example(context, /bestest[ -]?900\b/iu)); await watch("example", 8);
console.log("ERRORS", context.errors.length, JSON.stringify(context.errors.map((error: string) => error.slice(0, 260))).slice(0, 900));
await browser.close(); server.close(); process.exit(0);
