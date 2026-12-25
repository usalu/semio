/** ⏱️ Prints a run's own counters over time: bun run-pace.ts <site folder> [seconds] [picture] */
import {chromium} from "./site-context.ts";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
const [folder, seconds = "60", picture] = process.argv.slice(2), {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"]});
const page = await browser.newPage({viewport: {width: 1600, height: 1000}});
page.on("console", (message: any) => { if (message.type() === "error" || message.type() === "warning" && !/GL Driver/u.test(message.text())) console.log("[page]", message.text().slice(0, 500)); });
await page.goto(url + "?plugin=energy", {waitUntil: "domcontentloaded"});
await page.waitForFunction(() => document.documentElement.getAttribute("data-semio-os-ready") !== null && document.querySelector("[data-surface-id]"), undefined, {timeout: 120_000});
await page.waitForTimeout(3000);
const began = performance.now(), pace = Number(seconds) > 60 ? 10_000 : 4000;
await page.keyboard.press("Meta+Enter");
let last = "";
while (performance.now() - began < Number(seconds) * 1000) {
  await page.waitForTimeout(pace);
  const text = await page.evaluate(() => document.body.innerText), row = (name: string) => text.match(new RegExp(name + "[^\\n]*?(\\d+)"))?.[1] ?? "-";
  const state = text.match(/(Running|Complete|Failed|Paused|Aborted|Starting)[^\n]*/u)?.[0] ?? "no run";
  last = `${state} | warmup ${row("Warmup timesteps:")} run ${row("Run timesteps:")} tiers ${row("Quality tiers published:")} input ${row("Input bytes verified:")} heating ${row("Heating energy \\(Wh\\):")} cooling ${row("Cooling energy \\(Wh\\):")}`;
  console.log(`[${((performance.now() - began) / 1000).toFixed(0)} s] ${last}`);
  if (/Complete|ready to finalize|Failed/u.test(state)) { await page.waitForTimeout(3000); break; }
}
if (picture) await page.screenshot({path: picture});
await browser.close(); server.close(); process.exit(0);
