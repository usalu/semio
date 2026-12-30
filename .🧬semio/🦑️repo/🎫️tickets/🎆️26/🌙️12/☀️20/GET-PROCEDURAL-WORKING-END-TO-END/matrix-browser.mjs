/** 🧰️ What the example matrix and the import diagnosis share: one capped headless Chromium with a fresh profile, console errors, the swap gate and the settled wait. */
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
export const base = "http://127.0.0.1:6199/";

export function swapGate() {
  execFileSync("bash", [new URL("./gate.sh", import.meta.url).pathname].map(decodeURIComponent), { stdio: "pipe" });
}

export async function open() {
  swapGate();
  const context = await chromium.launchPersistentContext("", { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport: { width: 1440, height: 900 }, colorScheme: "dark", locale: "en-US", acceptDownloads: true });
  const page = context.pages()[0] ?? (await context.newPage());
  const errors = [];
  page.on("console", (message) => { if (message.type() === "error") errors.push(message.text().slice(0, 1500)); });
  page.on("pageerror", (error) => errors.push(`pageerror ${String(error.stack ?? error).slice(0, 1500)}`));
  return { context, page, errors };
}

export const look = (page) => page.evaluate(() => {
  const text = document.body.innerText;
  return { computing: (text.match(/Computing[^\n]*|Sampling edges/) ?? [null])[0], opening: /Opening example/.test(text), notices: [...new Set(text.match(/[^\n]*(refused|could not|cannot be shown|failed to load|extension failed)[^\n]{0,140}/g) ?? [])].map((n) => n.slice(0, 180)).slice(0, 4) };
});

export async function settle(page, limit) {
  const started = Date.now();
  let quiet = 0, seen;
  while (Date.now() - started < limit) {
    await page.waitForTimeout(3000);
    seen = await look(page);
    quiet = !seen.computing && !seen.opening ? quiet + 1 : 0;
    if (quiet >= 3) return { settled: true, seconds: (Date.now() - started) / 1000, ...seen };
  }
  return { settled: false, seconds: (Date.now() - started) / 1000, ...seen };
}
