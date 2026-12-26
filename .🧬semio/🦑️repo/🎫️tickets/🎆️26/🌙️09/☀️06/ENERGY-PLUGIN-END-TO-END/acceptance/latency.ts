/** ⏱️ How long a rename, its undo and a created zone take until the artifact tree, the inspector and the zone table show them, idle and during a run.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {MOD, ready} from "./lib.ts";
import {blur, control, deselect, families, listed, pick} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "latency", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(5000);
await deselect(context);
const zone = (await listed(context, families().find(entry => entry.family === "zones")!))[0]!;
await pick(context, zone.key);
const field = (await control(context, "zone.name.input"))!;
const watch = async (label: string, act: () => Promise<unknown>, tree: string, input: string) => {
  const began = performance.now(), seen: Record<string, number> = {};
  await act();
  while (performance.now() - began < 9000 && Object.keys(seen).length < 2) {
    const state = await page.evaluate(() => ({table: document.body.innerText, input: [...document.querySelectorAll<HTMLInputElement>("input")].find(element => element.id.endsWith("zone.name.input"))?.value ?? ""}));
    if (!seen.table && new RegExp(`\\t?${tree}\\b`, "u").test(state.table)) seen.table = performance.now() - began;
    if (!seen.input && state.input === input) seen.input = performance.now() - began;
    await page.waitForTimeout(40);
  }
  console.log("LATENCY", label, JSON.stringify(Object.fromEntries(Object.entries(seen).map(([key, value]) => [key, Math.round(value)]))));
};
const rename = async (name: string) => {await field.fill(name); await field.press("Enter");};
const undo = async () => {await blur(context); await page.keyboard.press(MOD + "+z");};
for (const run of [false, true]) {
  const names = run ? ["Echo", "Foxtrot"] : ["Alpha", "Bravo"];
  await watch(`rename ${names[0]} run=${run}`, () => rename(names[0]!), names[0]!, names[0]!);
  await page.waitForTimeout(3000);
  if (run) {await blur(context); await page.keyboard.press(MOD + "+Enter"); await page.waitForTimeout(700);}
  await watch(`rename ${names[1]} run=${run}`, () => rename(names[1]!), names[1]!, names[1]!);
  await watch(`undo to ${names[0]} run=${run}`, undo, names[0]!, names[0]!);
  await page.waitForTimeout(5000);
}
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 600));
await browser.close(); server.close(); process.exit(0);
