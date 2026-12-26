/** ✋️ Moves the selected zone by a drag, reads the corners of one of its walls and undoes it.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {camera, command, control, deselect, families, host, listed, pick, project, undo, type V} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "camera", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(5000);
console.log("CAMERA", JSON.stringify(await camera(context)), JSON.stringify(await host(context).boundingBox()));
const zone = (await listed(context, families().find(entry => entry.family === "zones")!))[0]!;
const corners = async () => {
  await deselect(context);
  const face = (await listed(context, families().find(entry => entry.family === "surfaces")!)).find(row => /East Wall/u.test(row.text))!;
  await pick(context, face.key);
  const field = await control(context, "surface.vertices.input");
  return field ? await field.inputValue() : "no field: " + JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[id*="surface."]')].map(element => element.id.split("/").at(-1)).slice(0, 30)));
};
const at = async (point: V) => project(await camera(context), await host(context).boundingBox(), point);
const state = async (label: string) => {
  const element = await host(context).evaluate((node: HTMLElement) => Object.fromEntries([...node.attributes].filter(entry => /engage|select|cursor|gumball|pointer/u.test(entry.name)).map(entry => [entry.name, entry.value.slice(0, 260)])));
  const zones = await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][aria-selected="true"]')].map(item => item.getAttribute("aria-label")));
  const meshes = await host(context).getAttribute("data-instances-json") ?? await host(context).getAttribute("data-meshes-json") ?? "";
  console.log("STATE", label, JSON.stringify(zones), "shape", meshes.length, [...meshes].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) >>> 0, 7), JSON.stringify(element).slice(0, 1200));
};
const drag = async (from: [number, number], to: [number, number], label: string) => {await page.mouse.move(from[0], from[1], {steps: 3}); await page.waitForTimeout(500); await chosen("hover"); await page.mouse.down(); await page.waitForTimeout(700); await chosen("pressed"); await state(label + " pressed"); await page.mouse.move(to[0], to[1], {steps: 10}); await page.waitForTimeout(900); await chosen("held"); await state(label + " held"); await page.mouse.up(); await page.waitForTimeout(2500); await state(label + " released");};
const roof = await at([4, 3, 2.7]);
const inner = async (label: string) => console.log("INNER", label, await host(context).evaluate((node: any) => {
  const key = Object.keys(node).find(name => name.startsWith("__reactFiber"))!;
  for (let fiber = node[key]; fiber; fiber = fiber.return) {
    const seen = new Set<object>();
    for (const holder of [fiber.memoizedProps, ...(() => {const states = []; for (let hook = fiber.memoizedState; hook && typeof hook === "object" && states.length < 200; hook = hook.next) states.push(Array.isArray(hook.memoizedState) ? hook.memoizedState[0] : hook.memoizedState); return states;})()]) {
      for (const value of [holder, holder?.selection, holder?.current]) if (value && typeof value === "object" && !seen.has(value)) {seen.add(value); if ("engagementSessionActive" in value || ("ids" in value && "mergeMode" in value)) return JSON.stringify(value).slice(0, 700);}
    }
  }
  return "not found";
}));
await deselect(context); await pick(context, zone.key); await page.waitForTimeout(1500);
await Bun.write(work + "/scene.json", JSON.stringify({roof, box: await host(context).boundingBox(), camera: await camera(context), instances: JSON.parse(await host(context).getAttribute("data-instances-json")), meshes: JSON.parse(await host(context).getAttribute("data-meshes-json"))}));
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
