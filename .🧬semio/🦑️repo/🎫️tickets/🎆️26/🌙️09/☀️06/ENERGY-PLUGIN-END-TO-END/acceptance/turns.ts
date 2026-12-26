/** 🧵️ The worker messages between a rename and its appearance, with their times.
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
  if (run) {await blur(context); await page.keyboard.press(MOD + "+Enter"); await page.waitForTimeout(700);}
  await page.evaluate(() => {(globalThis as any).__turns.length = 0; (globalThis as any).__began = performance.now();});
  await watch(`rename run=${run}`, () => rename(run ? "Bravo" : "Alpha"), run ? "Bravo" : "Alpha", run ? "Bravo" : "Alpha");
  const turns: [number, string][] = await page.evaluate(() => (globalThis as any).__turns.map(([at, text]: [number, string]) => [at - (globalThis as any).__began, text]));
  for (const [at, line] of turns.slice(0, 60)) console.log("TURN", run, Math.round(at), line);
  await page.waitForTimeout(3000);
}
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 600));
await browser.close(); server.close(); process.exit(0);
