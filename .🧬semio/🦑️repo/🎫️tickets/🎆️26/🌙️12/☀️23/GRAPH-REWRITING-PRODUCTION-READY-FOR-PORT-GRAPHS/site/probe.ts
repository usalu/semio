/** 🔬️ Opens the served site in Chromium, waits, prints notices, console and timings, and saves a screenshot. Usage: bun probe.ts <seconds> <screenshot.png> [<url>] */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
const { chromium } = await loadPlaywrightV1(join(import.meta.dirname, "../../../../../../../.."));
const browser = await chromium.launch({ headless: true, channel: process.env.PROBE_CHANNEL ?? "chromium", args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan,WebGPU", "--use-angle=metal", "--enable-gpu"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: process.env.PROBE_LOCALE ?? "en-US" });
const started = performance.now(), lines: string[] = [];
page.on("console", (message: any) => lines.push(`${((performance.now() - started) / 1000).toFixed(1)} ${message.type()} ${message.text().slice(0, 1200)}`));
page.on("pageerror", (error: Error) => lines.push(`PAGEERROR ${error.stack?.slice(0, 900)}`));
page.on("response", (response: any) => { if (response.status() >= 400) lines.push(`${response.status()} ${decodeURIComponent(response.url())}`); });
await page.goto(process.argv[4] ?? "http://127.0.0.1:6190/");
await page.waitForTimeout(Number(process.argv[2]) * 1000);
if (process.env.PROBE_STEPS) await new (Object.getPrototypeOf(async () => {}).constructor)("page", "say", process.env.PROBE_STEPS)(page, (text: unknown) => lines.push(`${((performance.now() - started) / 1000).toFixed(1)} SAY ${typeof text === "string" ? text : JSON.stringify(text)}`));
if (process.env.PROBE_EVAL) console.log(JSON.stringify(await page.evaluate(process.env.PROBE_EVAL)));
await page.screenshot({ path: process.argv[3] });
console.log([...new Set(lines)].filter((line) => !process.env.PROBE_SKIP || !new RegExp(process.env.PROBE_SKIP).test(line)).slice(0, 60).join("\n"));
await browser.close();
