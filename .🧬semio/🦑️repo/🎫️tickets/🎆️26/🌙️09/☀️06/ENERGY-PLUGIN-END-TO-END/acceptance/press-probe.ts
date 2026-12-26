/** ✋️ Moves the selected zone by a drag, reads the corners of one of its walls and undoes it.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {camera, control, deselect, families, host, listed, pick, project, undo, type V} from "./model.ts";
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
const drag = async (from: [number, number], to: [number, number], label: string) => {await page.mouse.move(from[0], from[1], {steps: 3}); await page.waitForTimeout(500); await page.mouse.down(); await page.waitForTimeout(300); await state(label + " pressed"); await page.mouse.move(to[0], to[1], {steps: 10}); await page.waitForTimeout(600); await state(label + " held"); await page.mouse.up(); await page.waitForTimeout(2500); await state(label + " released");};
const roof = await at([4, 3, 2.7]);
const full = async (label: string) => console.log("FULL", label, (await host(context).getAttribute("data-selection-json"))?.replace(/"(selectedIds|activeObjectId|targetVolumeIds)":[^,]*,?/gu, ""), "MESH", (await host(context).getAttribute("data-meshes-json") ?? "").length, "POS", (await host(context).getAttribute("data-meshes-json") ?? "").slice(0, 200));
await page.mouse.click(roof[0], roof[1]); await page.waitForTimeout(2000); await full("clicked the roof");
for (const [dx, dy] of [[0, 0], [60, 40], [-80, -20], [120, 60]]) {
  await page.mouse.move(roof[0] + dx!, roof[1] + dy!, {steps: 3}); await page.waitForTimeout(600);
  console.log("UNDER", dx, dy, await host(context).evaluate((node: HTMLElement) => JSON.parse(node.getAttribute("data-guest-selection-json") ?? "{}").hoveredId), await page.evaluate(([x, y]: number[]) => document.elementsFromPoint(x!, y!).slice(0, 4).map(node => node.tagName + "." + (node.getAttribute("data-slot") ?? node.id ?? "")).join(" > "), [roof[0] + dx!, roof[1] + dy!]));
}
await page.mouse.move(roof[0], roof[1], {steps: 3}); await page.waitForTimeout(500); await page.mouse.down(); await page.waitForTimeout(500); await full("pressed"); await page.screenshot({path: work + "/pressed.png"}); await page.mouse.up();
console.log("INST", (await host(context).getAttribute("data-instances-json"))?.slice(0, 1700)); console.log("KEYS", await host(context).evaluate((node: HTMLElement) => JSON.stringify(JSON.parse(node.getAttribute("data-meshes-json") ?? "[]").map((mesh: any) => [Object.keys(mesh), mesh.id, Object.keys(mesh.data ?? {}), (mesh.data?.positions ?? []).slice(0, 12)])).slice(0, 1500)));
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
