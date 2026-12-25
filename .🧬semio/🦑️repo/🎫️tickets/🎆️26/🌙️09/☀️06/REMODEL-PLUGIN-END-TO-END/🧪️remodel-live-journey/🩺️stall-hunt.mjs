/** 🩺️ Imports the 36 orbit photos again and again until one import stops moving for 25 s, then writes the last trace lines, the turn counters and what one panel click changes.
 * Usage: bun <this file> --url <site> --out <dir> [--rounds 8] [--toggle] */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { openSession, orbitFrames } from "./📜️journey.mjs";
const option = (name, fallback) => (process.argv.includes(`--${name}`) ? process.argv[process.argv.indexOf(`--${name}`) + 1] : fallback);
const out = resolve(option("out", "stall-hunt"));
mkdirSync(out, { recursive: true });
const { chromium } = createRequire(`${process.env.HOME}/.rb/pg/package.json`)("@playwright/test");
/** 📼️ Keeps the last messages between the page and its workers, long arrays and strings shortened. */
const recordMessages = () => {
  const ring = (window.__messages = []);
  const short = (value, depth = 0) => {
    if (typeof value === "string") return value.length > 90 ? `${value.slice(0, 90)}…${value.length}` : value;
    if (typeof value === "bigint") return `${value}n`;
    if (!value || typeof value !== "object") return typeof value === "function" ? "fn" : value;
    if (ArrayBuffer.isView(value) || value instanceof ArrayBuffer) return `<${value.byteLength} bytes>`;
    if (depth > 7) return "…";
    if (Array.isArray(value)) return value.length > 12 ? [...value.slice(0, 3).map(item => short(item, depth + 1)), `…${value.length}`] : value.map(item => short(item, depth + 1));
    return Object.fromEntries(Object.entries(value).slice(0, 24).map(([key, item]) => [key, short(item, depth + 1)]));
  };
  const keep = (way, data) => { ring.push(`${performance.now().toFixed(0)} ${way} ${JSON.stringify(short(data)).slice(0, 3000)}`); if (ring.length > 160) ring.shift(); };
  const Original = window.Worker;
  window.Worker = class extends Original {
    constructor(...args) { super(...args); super.addEventListener("message", event => keep("<", event.data)); }
    postMessage(data, ...rest) { keep(">", data); if (data?.commandPage && (window.__pages = (window.__pages ?? 0) + 1) % 25 === 0) { Error.stackTraceLimit = 60; (window.__stacks ??= []).push(`${performance.now().toFixed(0)} ${data.commandPage.cursor.kind}\n${new Error().stack}`); if (window.__stacks.length > 30) window.__stacks.shift(); } return super.postMessage(data, ...rest); }
  };
  const port = MessagePort.prototype.postMessage;
  MessagePort.prototype.postMessage = function (data, ...rest) { keep("p>", data); return port.call(this, data, ...rest); };
};
for (let round = 1; round <= Number(option("rounds", "8")); round++) {
  const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-unsafe-swiftshader"] });
  const newContext = browser.newContext.bind(browser), newPage = browser.newPage.bind(browser);
  browser.newContext = async options => { const context = await newContext(options); await context.addInitScript(recordMessages); return context; };
  browser.newPage = async options => { const page = await newPage(options); await page.addInitScript(recordMessages); return page; };
  const lines = [];
  try {
    const session = await openSession(browser, {});
    const { page } = session;
    page.on("console", message => { lines.push(`${session.now().toFixed(2)} ${message.text()}`); if (lines.length > 60000) lines.splice(0, 30000); });
    await page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    await page.reload();
    await page.waitForTimeout(5000);
    await session.show("remodeling.media");
    const count = async () => Math.max(0, ...[...(await session.text()).matchAll(/(\d+) photos/g)].map(match => Number(match[1])));
    await session.importFiles("Import photos", orbitFrames);
    let best = 0, moved = Date.now();
    const started = Date.now();
    while (best < 36 && Date.now() - moved < 25000) {
      await page.waitForTimeout(500);
      if (process.argv.includes("--toggle")) { await session.panel("remodeling.media").first().click(); await page.waitForTimeout(300); await session.panel("remodeling.media").first().click(); }
      const now = await count();
      if (now > best) { best = now; moved = Date.now(); }
    }
    console.log(`round ${round}: ${best} of 36 after ${((Date.now() - started) / 1000).toFixed(1)} s, ${lines.length} trace lines`);
    console.log(lines.filter(line => line.includes("CAPTURE")).slice(-4).map(line => line.slice(0, 900)).join("\n"));
    if (best < 36) {
      const at = lines.length;
      await page.waitForTimeout(3000);
      console.log(`lines in 3 s of silence: ${lines.length - at}`);
      await session.panel("os.task-manager").first().click();
      await page.waitForTimeout(4000);
      console.log(`after one click: ${await count()} photos; tasks: ${(await session.text()).slice(-500).replace(/\n/g, " | ")}`);
      await page.screenshot({ path: join(out, "stall.png") });
      writeFileSync(join(out, "stacks.log"), ((await page.evaluate(() => window.__sent2)) ?? []).join("\n\n"));
      writeFileSync(join(out, "messages.log"), (await page.evaluate(() => window.__messages)).join("\n"));
      writeFileSync(join(out, "trace.log"), lines.slice(-6000).join("\n"));
      await browser.close();
      process.exit(3);
    }
  } catch (error) { console.log(`round ${round}: ${String(error.message).slice(0, 300)}`); }
  await browser.close().catch(() => {});
}
