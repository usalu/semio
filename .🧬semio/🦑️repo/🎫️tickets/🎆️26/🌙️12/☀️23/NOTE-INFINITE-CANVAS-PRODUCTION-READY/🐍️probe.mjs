/** 🔭️ One-off look at the served site: boots it, waits, then prints what is on screen and saves a screenshot. Argument: a module
 * under this folder whose default export receives the page after boot (optional). */
import { chromium } from "playwright";
const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6081/";
const browser = await chromium.launch({ args: ["--use-angle=metal", "--ignore-gpu-blocklist"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-US", permissions: ["clipboard-read", "clipboard-write"] })).newPage();
const lines = [];
page.on("console", (m) => m.type() !== "debug" && lines.push(`${m.type()} ${m.text().slice(0, 300)}`));
page.on("pageerror", (e) => lines.push(`pageerror ${String(e.stack).slice(0, 500)}`));
await page.goto(url);
await page.waitForTimeout(Number(process.env.PROBE_WAIT ?? 20000));
if (process.argv[2]) await (await import(process.argv[2])).default(page);
else
  console.log(await page.evaluate(() => {
    const chain = (e) => { const out = []; while (e && out.length < 20) { const s = getComputedStyle(e), r = e.getBoundingClientRect(); out.push(`${e.tagName}${e.id ? "#" + e.id : ""} ${[...e.attributes].filter((a) => a.name.startsWith("data-")).map((a) => `${a.name}=${a.value.slice(0, 30)}`).join(" ")} ${Math.round(r.width)}x${Math.round(r.height)} vis=${s.visibility} disp=${s.display} op=${s.opacity}`); e = e.parentElement; } return out; };
    return JSON.stringify({ surfaces: [...document.querySelectorAll("[data-surface-id]")].map((e) => e.dataset.surfaceId), blocks: document.querySelectorAll("[data-ink-block-id]").length, ready: Boolean(document.querySelector("[data-semio-os-ready]")), chain: chain(document.querySelector("[data-ink-world]") ?? document.querySelector("[data-semio-os-ready]")), body: document.body.innerText.slice(0, 1500) }, null, 1);
  }));
await page.screenshot({ path: new URL("./🗑️generated/verify/probe.png", import.meta.url).pathname.replace(/%[0-9A-F]{2}(%[0-9A-F]{2})*/g, decodeURIComponent) });
console.log(lines.slice(-25).join("\n"));
await browser.close();
