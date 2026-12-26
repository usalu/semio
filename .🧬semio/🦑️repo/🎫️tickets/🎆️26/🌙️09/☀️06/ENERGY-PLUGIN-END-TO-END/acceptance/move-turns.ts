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
await page.addInitScript(() => {
  const state = (globalThis as any).__turns = [] as [number, string][];
  const post = Worker.prototype.postMessage, heard = new WeakSet<Worker>();
  const show = (value: unknown) => JSON.stringify(value, (_, item) => item instanceof Uint8Array || item instanceof ArrayBuffer ? new TextDecoder().decode(item).replace(/[^ -~]+/gu, "~").slice(0, 900) : typeof item === "bigint" ? String(item) : item) ?? "";
  Worker.prototype.postMessage = function (this: Worker, message: any, ...rest: any[]) {
    if (!heard.has(this)) {heard.add(this); this.addEventListener("message", (event: MessageEvent) => {try {state.push([performance.now(), "< " + show(event.data).slice(0, 6000)]);} catch {}});}
    try {state.push([performance.now(), "> " + show(message).slice(0, 700)]);} catch {}
    return (post as any).call(this, message, ...rest);
  } as typeof post;
});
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
await deselect(context); await pick(context, zone.key); await page.waitForTimeout(800); await state("picked the zone row");
await page.evaluate(() => {(globalThis as any).__turns.length = 0; (globalThis as any).__began = performance.now();});
const at0 = () => page.evaluate(() => performance.now() - (globalThis as any).__began);
const step = async (label: string, act: () => Promise<unknown>, pause: number) => {console.log("STEP", label, Math.round(await at0())); await act(); await page.waitForTimeout(pause);};
await step("hover", () => page.mouse.move(roof[0], roof[1], {steps: 3}), 700);
await step("down", () => page.mouse.down(), 700);
await step("drag", () => page.mouse.move(roof[0] + 90, roof[1] + 20, {steps: 4}), 1200);
await step("up", () => page.mouse.up(), 4000);
await state("released");
const turns: [number, string][] = await page.evaluate(() => (globalThis as any).__turns.map(([at, text]: [number, string]) => [at - (globalThis as any).__began, text]));
for (const [at, line] of turns) if (line.startsWith("> ") && /"kind":(1|9|29),"pageIndex/u.test(line)) {const said = line.match(/"bytes":"([^"]*)/u)?.[1]?.replace(/\\u[0-9a-f]{4}|\\[a-z]/gu, "~") ?? ""; if (/pointer|select|Select|hover|gesture/iu.test(said)) console.log("SENT", Math.round(at), said.match(/(world-?pointer-?\w*|interactionSelect|interactionHover|clearSelection|gesture-\w+)/iu)?.[0], said.replace(/.*(address|commandId|arguments)~/u, "").slice(0, 330));}
await deselect(context); await pick(context, zone.key);
console.log("TYPED", await command(context, "move-selection", {dx: "2", dy: "1", dz: "0"})); await page.waitForTimeout(3000); await state("typed move");
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
