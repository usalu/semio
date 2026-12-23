/** 📨️ Page↔worker traffic of an example open: counts message kinds both ways and screenshots the Tasks window. Usage (repo root): node <this file>; env PROBE_URL, PROBE_OUT, SECONDS. */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", process.env.PROBE_OUT ?? "orbit-traffic");
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ headless: true, channel: process.env.PROBE_CHANNEL ?? "chrome", args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=metal"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.addInitScript(() => {
  localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
  const counts = (window.__traffic = { sent: {}, received: {}, samples: [], last: {} });
  const describe = (value, depth = 0) => {
    if (value === null || typeof value !== "object") return typeof value === "string" ? value.slice(0, 40) : typeof value;
    if (ArrayBuffer.isView(value) || value instanceof ArrayBuffer) return `bytes`;
    if (depth > 2) return "…";
    return Object.entries(value).slice(0, 10).map(([k, v]) => `${k}=${k === "kind" || k === "type" || k === "op" || k === "method" ? String(v) : typeof v === "object" ? `{${describe(v, depth + 1)}}` : typeof v}`).join(",");
  };
  const tally = (side, data) => {
    const key = describe(data).slice(0, 300);
    counts[side][key] = (counts[side][key] ?? 0) + 1;
    counts.last[side] = { at: performance.now(), key };
    if (counts.samples.length < 400) counts.samples.push(`${performance.now().toFixed(0)} ${side} ${key}`);
  };
  const Native = window.Worker;
  window.Worker = class extends Native {
    constructor(...args) {
      super(...args);
      this.addEventListener("message", (e) => tally("received", e.data));
    }
    postMessage(data, ...rest) {
      tally("sent", data);
      return super.postMessage(data, ...rest);
    }
  };
});
const lines = [];
page.on("console", (m) => lines.length < 6000 && lines.push(`${m.type()} ${m.text().slice(0, 900)}`));
await page.goto(process.env.PROBE_URL ?? "http://127.0.0.1:60345/?example=demo-session", { waitUntil: "commit", timeout: 120000 });
const seconds = Number(process.env.SECONDS ?? 40);
await new Promise((resolve) => setTimeout(resolve, (seconds / 2) * 1000));
await page.getByText("Tasks", { exact: true }).first().click({ timeout: 10000, force: true }).catch((e) => console.log(String(e).slice(0, 200)));
await new Promise((resolve) => setTimeout(resolve, (seconds / 2) * 1000));
const traffic = await page.evaluate(() => ({ ...window.__traffic, now: performance.now(), text: document.body.innerText.replace(/\s+/g, " ").slice(0, 1500), bars: [...document.querySelectorAll("[role=progressbar], progress")].map((e) => e.outerHTML.slice(0, 300)) }));
writeFileSync(join(out, "traffic.json"), JSON.stringify(traffic, null, 1));
await page.screenshot({ path: join(out, "tasks.png") });
writeFileSync(join(out, "console.txt"), lines.join("\n"));
await browser.close();
