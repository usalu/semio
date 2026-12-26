/** 🖱️ One drag with the zone tool step by step: what the pointer sends, what the plugin answers and the preview after each phase.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {camera, host, preview, project, type V} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "draw-drag", {count: 0});
let pressed = false;
page.on("console", (message: any) => {if (pressed && !/GL Driver|^(SENT|REPLY) |TRACE/u.test(message.text())) console.log("AFTER", message.type(), message.text().slice(0, 700));});
page.on("worker", (worker: any) => worker.on("console", (message: any) => {if (pressed) console.log("AFTER worker", message.type(), message.text().slice(0, 700));}));
await page.addInitScript(() => {
  const post = Worker.prototype.postMessage, watched = new Set<string>(), heard = new WeakSet<Worker>();
  const show = (value: unknown) => JSON.stringify(value, (_, item) => item instanceof Uint8Array || item instanceof ArrayBuffer ? new TextDecoder().decode(item).slice(0, 2400) : typeof item === "bigint" ? String(item) : item);
  Worker.prototype.postMessage = function (this: Worker, message: any, ...rest: any[]) {
    if (!heard.has(this)) {heard.add(this); this.addEventListener("message", (event: MessageEvent) => {try {
      const data = event.data, value = data?.value;
      if (!watched.size) return;
      const telling = data?.ok === false || value?.effects?.length || value?.commandIngress && !/command-pending|idle/u.test(value.commandIngress.tag) || /fault|refus|notice|rejected|invalid/iu.test(show(value?.commandIngress ?? data) + show(value?.status ?? ""));
      if (telling) console.log("REPLY " + show({requestId: data.requestId, ok: data.ok, error: data.error, ingress: value?.commandIngress, status: value?.status, effects: value?.effects}).slice(0, 2400));
    } catch {}});}
    try {const seen = show(message); if (/ointer|gesture/u.test(seen)) {watched.add(message?.requestId); console.log("SENT " + seen.slice(0, 3000));}} catch {}
    return (post as any).call(this, message, ...rest);
  } as typeof post;
});
page.on("console", (message: any) => {if (/^(SENT|REPLY) /u.test(message.text())) console.log(message.text().slice(0, 3000));});
page.on("console", (message: any) => {if (message.type() === "warning" && !/GL Driver/u.test(message.text()) || /refus|draw-zone/u.test(message.text())) console.log("WARN", message.text().slice(0, 600));});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(4000);
const zones = () => page.evaluate(() => document.body.innerText.match(/Zones: \d+/u)?.[0] ?? "?");
const marks = async (label: string) => console.log("STEP", label, await zones(), JSON.stringify(await preview(context)).slice(0, 900));
const screen = async (point: V) => project(await camera(context), await host(context).boundingBox(), point);
const box = await host(context).boundingBox();
console.log("STEP box", JSON.stringify(box), "canvas", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("canvas")].map(element => {const {x, y, width, height} = element.getBoundingClientRect(); return [x, y, width, height];}))));
await host(context).evaluate((element: HTMLElement) => element.focus());
await page.keyboard.press("z");
await page.waitForTimeout(1500);
for (let round = 0; round < 2; round++) {
  const from = await screen([10, round * -5, 0]), to = await screen([13, 3 + round * -5, 0]);
  console.log("STEP from", from.join(","), "to", to.join(","));
  await page.mouse.move(from[0], from[1], {steps: 4});
  await page.waitForTimeout(1500);
  await marks("hover");
  await page.mouse.down();
  await page.waitForTimeout(1500);
  await marks("down");
  await page.mouse.move(to[0], to[1], {steps: 8});
  await page.waitForTimeout(1500);
  await marks("moved");
  await page.mouse.up();
  await page.waitForTimeout(6000);
  await marks("up");
  await page.screenshot({path: join(work!, `drag-${round}.png`)});
}
console.log("ERRORS", JSON.stringify(context.errors.slice(0, 4)).slice(0, 700));
await browser.close();
server.close();
