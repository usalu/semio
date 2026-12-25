/** 🩺️ One visit of a served export with everything the page says: console, failed requests, the shell's state once a second, a picture at the end.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> [seconds] */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {args, chromium} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path)), seconds = Number(process.argv[4] ?? 200);
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage(), started = Date.now();
const say = (kind: string, text: string) => console.log(`[${((Date.now() - started) / 1000).toFixed(1)}s ${kind}] ${text.slice(0, 700)}`);
page.on("console", (message: any) => say(message.type(), message.text()));
page.on("pageerror", (error: Error) => say("pageerror", String(error.stack ?? error)));
page.on("crash", () => say("crash", "the page crashed"));
page.context().on("request", (request: any) => say("request", decodeURI(new URL(request.url()).pathname)));
page.context().on("requestfinished", (request: any) => {if (/wasm|plugin-modules/u.test(decodeURI(request.url()))) say("received", decodeURI(new URL(request.url()).pathname));});
page.on("worker", (worker: any) => {say("worker", decodeURI(worker.url())); worker.on("console", (message: any) => say("worker " + message.type(), message.text())); worker.on("close", () => say("worker closed", decodeURI(worker.url())));});
page.on("requestfailed", (request: any) => say("requestfailed", decodeURI(request.url()) + " " + request.failure()?.errorText));
page.on("response", (reply: any) => {if (reply.status() >= 400) say("refused", reply.status() + " " + decodeURI(reply.url()));});
await page.goto(url + "?plugin=" + (process.env.PROBE_PLUGIN ?? "energy"));
let seen = "";
while ((Date.now() - started) / 1000 < seconds) {
  const state: string = await page.evaluate(() => JSON.stringify([[...document.documentElement.attributes].filter(a => a.name.startsWith("data-semio")).map(a => `${a.name}=${a.value.slice(0, 200)}`), document.querySelectorAll("[data-surface-id]").length, document.body.innerText.replace(/\s+/gu, " ").slice(0, 300)])).catch(error => "unreadable " + error);
  if (state !== seen) say("state", seen = state);
  if (/data-semio-os-error|data-semio-os-ready[^\]]*\],[1-9]/u.test(state)) break;
  await page.waitForTimeout(1000);
}
await page.waitForTimeout(5000);
await page.screenshot({path: join(work!, "probe.png")}).catch(error => say("screenshot", String(error)));
await browser.close();
server.close();
