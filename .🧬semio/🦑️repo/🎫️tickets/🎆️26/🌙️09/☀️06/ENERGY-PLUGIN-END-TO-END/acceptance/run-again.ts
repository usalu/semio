/** 🔂️ Times whole-year runs one after another in one page: the same case again, another case, and after a cancelled run.
 * usage: bun <this file> <exported folder> <work folder> [step,…] with a step of `<case>`, `again`, `cancel` or `colours` (what the shortcut with Shift starts) */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ABORTED, MOD, RUNNING, example, ready, shows, start, text, until} from "./lib.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const steps = (process.argv[4] ?? "again,again,again,900,600").split(",");
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "again", {count: 0});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
const done = async () => ((await text(context)).match(/Finalized/gu) ?? []).length;
for (const step of steps) {
  if (step === "cancel") {await start(context); await shows(context, RUNNING, 30_000); await page.keyboard.press(MOD + "+."); console.log("AGAIN cancel", await shows(context, ABORTED, 30_000)); await page.keyboard.press("Escape"); continue;}
  if (step === "colours") {await page.keyboard.press(MOD + "+Shift+Enter"); await page.waitForTimeout(1000); await page.keyboard.press("Escape"); console.log("AGAIN colours"); continue;}
  if (step !== "again") await example(context, new RegExp(`bestest[ -]?${step}\\b`, "iu"));
  await page.waitForTimeout(1000);
  const before = await done(), began = performance.now(), marks: string[] = [];
  await start(context);
  let last = "", ran = false;
  const ended = await until(async () => {const now = await text(context), state = now.match(/Running · [^\n]{0,60}/u)?.[0] ?? ""; ran ||= Boolean(state); if (state !== last && marks.length < 400) {last = state; marks.push(Math.round(performance.now() - began) + " " + state);} return ran && !state && (now.match(/Finalized/gu) ?? []).length >= Math.max(1, before);}, 170_000, 200);
  console.log("AGAIN", step, ended ? "done" : "NOT DONE", Math.round(performance.now() - began), "ms |", [0, 1, 2, 3, 4].map(part => marks[Math.floor(part * (marks.length - 1) / 4)]).join(" | "));
}
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 500));
await browser.close(); server.close(); process.exit(0);
