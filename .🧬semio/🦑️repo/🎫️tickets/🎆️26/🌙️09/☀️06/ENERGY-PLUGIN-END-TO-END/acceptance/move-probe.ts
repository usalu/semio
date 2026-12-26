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
const shape = async (label: string) => console.log("SHAPE", label, await host(context).evaluate((node: HTMLElement) => JSON.stringify(Object.fromEntries(JSON.parse(node.getAttribute("data-meshes-json") ?? "[]").filter((mesh: any) => /surface-(41|44)|window-50/u.test(mesh.id)).map((mesh: any) => [mesh.id, mesh.data.positions.slice(0, 9).map((value: number) => Math.round(value * 100) / 100).join(",")])))));
const chosen = async (label: string) => console.log("CHOSEN", label, await host(context).evaluate((node: HTMLElement) => node.getAttribute("data-guest-selection-json")?.slice(0, 90) + " marks " + JSON.parse(node.getAttribute("data-engagement-preview-json") ?? "[]").length), JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][aria-selected="true"]')].map(item => item.getAttribute("aria-label")))));
const pull = async (from: [number, number], dx: number, dy: number) => {await page.mouse.move(from[0], from[1], {steps: 3}); await page.waitForTimeout(500); await chosen("hover"); await page.mouse.down(); await page.waitForTimeout(700); await chosen("pressed"); await page.mouse.move(from[0] + dx, from[1] + dy, {steps: 10}); await page.waitForTimeout(900); await chosen("held"); await page.mouse.up(); await page.waitForTimeout(2500); await chosen("released");};
await shape("start");
await deselect(context); await pick(context, zone.key); await page.waitForTimeout(800);
await pull(roof, 90, 20); await shape("zone moved by a drag");
await undo(context); await page.waitForTimeout(2500); await shape("undone");
console.log("TYPED", await command(context, "move-selection", {dx: "2", dy: "1", dz: "0"})); await page.waitForTimeout(3000); await shape("moved by values");
await undo(context); await page.waitForTimeout(2500); await shape("undone");
await page.mouse.click(5, 940); await page.waitForTimeout(500);
await page.mouse.click(roof[0], roof[1]); await page.waitForTimeout(1500);
const edge = await at([8, 6, 2.7]), inward: [number, number] = [edge[0] - 6, edge[1]];
await pull(inward, 40, 0); await shape("roof corner dragged"); await page.screenshot({path: work + "/zone.png"});
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
