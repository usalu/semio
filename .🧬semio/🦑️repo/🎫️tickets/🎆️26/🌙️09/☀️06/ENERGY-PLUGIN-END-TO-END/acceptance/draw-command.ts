/** 📐️ The typed drawing command step by step: the command row, its argument fields, the run button, the zone count after it and the page's messages.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {click, ready, text} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive: true});
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "draw-command", {count: 0});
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
    try {const seen = show(message); if (/draw-zone/u.test(seen)) {watched.add(message?.requestId); console.log("SENT " + seen.slice(0, 3000));}} catch {}
    return (post as any).call(this, message, ...rest);
  } as typeof post;
});
page.on("console", (message: any) => {if (/^(SENT|REPLY) /u.test(message.text())) console.log(message.text().slice(0, 3000));});
page.on("console", (message: any) => {if (message.type() === "warning" && !/GL Driver/u.test(message.text()) || /refus|draw-zone/u.test(message.text())) console.log("WARN", message.text().slice(0, 600));});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(4000);
const ids = () => page.evaluate(() => [...document.querySelectorAll('[id*="draw-zone"]')].map(element => `${element.id} ${element.tagName}${element.getClientRects().length ? "" : " hidden"}`).filter(line => !/\.arg\./u.test(line)));
console.log("STEP palette", await click(context, "framework.category.command"), JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[id^="command.category."]')].map(element => element.id).slice(0, 12))));
await page.waitForTimeout(1500);
const categories = page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])'), row = page.locator('[id^="command."][id$=".draw-zone"]:not([id^="command.category."])').first();
for (let index = 0; index < await categories.count() && !await row.isVisible().catch(() => false); index++) await categories.nth(index).click().catch(() => {});
console.log("STEP row visible", await row.isVisible().catch(() => false), JSON.stringify(await ids()));
await row.click({timeout: 5000}).catch(error => console.log("STEP row click failed", String(error).split("\n")[0]));
await page.waitForTimeout(1500);
console.log("STEP form", JSON.stringify(await ids()), (await text(context)).match(/[^\n]*(by values|nach Werten|at least three|drei Punkte)[^\n]*/giu)?.slice(0, 3).join(" | "));
await page.screenshot({path: join(work!, "form.png")});
const zones = () => page.evaluate(() => document.body.innerText.match(/Zones: \d+/u)?.[0] ?? "?");
console.log("STEP before", await zones());
for (const [key, value] of [["x", "10"], ["y", "0"], ["width", "3"], ["depth", "3"], ["height", "3"], ["name", "Acceptance"], ["base", "0"]]) {
  await page.locator(`[id$=".draw-zone.arg.${key}.input"]`).first().fill(value!).catch(error => console.log("STEP fill failed", key, String(error).split("\n")[0]));
}
const buttons = await page.evaluate(() => [...document.querySelectorAll("button")].filter(element => /draw-zone|^(Run|Execute|Apply|Ausführen)$/iu.test(element.id + " " + (element.textContent ?? "").trim()) && element.getClientRects().length).map(element => `${element.id} "${(element.textContent ?? "").trim().slice(0, 30)}" ${element.disabled}`));
console.log("STEP buttons", JSON.stringify(buttons));
pressed = true;
await page.locator('[id$=".draw-zone-execute"]').first().click({timeout: 5000}).catch(error => console.log("STEP execute failed", String(error).split("\n").slice(0, 6).join(" / ")));
await page.waitForTimeout(12_000);
console.log("STEP after enter", await zones());
console.log("STEP notes", JSON.stringify((await page.evaluate(() => [...document.querySelectorAll('[role="alert"], [role="status"], [data-slot*="toast"], [data-slot*="notice"]')].map(element => (element.textContent ?? "").trim()).filter(Boolean))).slice(0, 6)));
await page.screenshot({path: join(work!, "filled.png")});
console.log("ERRORS", JSON.stringify(context.errors.slice(0, 4)).slice(0, 700));
await browser.close();
server.close();
