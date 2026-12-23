/** 🔭️ Boots the served playground in a headless system Chrome and reports the shell, canvases, failed requests and console errors. Usage: bun <this file> [url] [screenshot] [seconds] */
import { createRequire } from "node:module";

const { chromium } = createRequire(`${process.env.SEMIO_PLAYGROUND_COPY ?? `${process.env.HOME}/.rb/pg`}/package.json`)("@playwright/test");
const [url = "http://127.0.0.1:60345/?example=demo", shot, seconds = "45"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [], failed = [];
page.on("console", message => { if (message.type() === "error") errors.push(message.text().slice(0, 500)); });
page.on("pageerror", error => errors.push(`pageerror: ${String(error.stack ?? error).slice(0, 700)}`));
page.on("response", response => { if (response.status() >= 400) failed.push(`${response.status()} ${decodeURIComponent(response.url())}`); });
await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
await page.waitForTimeout(Number(seconds) * 1000);
const facts = await page.evaluate(() => ({
  canvases: [...document.querySelectorAll("canvas")].map(canvas => `${canvas.width}x${canvas.height}`),
  surfaces: document.querySelectorAll("[data-drawing-surface]").length,
  windows: [...document.querySelectorAll('[data-slot="mode-dock-tab"]')].map(tab => tab.textContent.trim()),
  text: document.body.innerText.replace(/\s+/g, " ").slice(0, 900),
}));
if (shot) await page.screenshot({ path: shot });
console.log(JSON.stringify({ ...facts, errors: [...new Set(errors)], failed: [...new Set(failed)] }, null, 2));
await browser.close();
