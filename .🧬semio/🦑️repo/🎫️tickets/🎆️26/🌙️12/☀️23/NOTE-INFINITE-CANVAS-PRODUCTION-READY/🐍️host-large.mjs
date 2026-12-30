/** 🐘️ Latency on the built note site with many blocks and much text: `node 🐍️host-large.mjs` (`SEMIO_PERF_BLOCKS`, default 5000). */
import { chromium } from "playwright";
import { document5000 } from "./🐍️journeys-large.mjs";
import { act, blocks, canvasSelector, clearNote, mod, ready, scene, until, url } from "./🐍️journey-lib.mjs";

const count = Number(process.env.SEMIO_PERF_BLOCKS ?? 5000);
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US" })).newPage();
const faults = [];
page.on("pageerror", (error) => faults.push(String(error).slice(0, 200)));
page.on("console", (message) => message.type() === "error" && faults.push(message.text().slice(0, 220)));
await page.goto(url);
await ready(page);
await clearNote(page);
let started = Date.now();
await act(page, "loadDocumentJson", { json: document5000(count) });
await until(page, (now) => now.length >= count, 120000);
console.log("load ms", Date.now() - started, "blocks", (await blocks(page)).length, "scene bytes", (await scene(page))?.bytes, faults.slice(0, 2));
await page.waitForTimeout(3000);

/** ⏱️ Frame intervals while `run` drives the pointer. */
const frames = async (label, run) => {
  await page.evaluate(() => {
    window.__frames = [];
    let last = performance.now();
    const tick = (now) => {
      window.__frames.push(now - last);
      last = now;
      window.__ticking = requestAnimationFrame(tick);
    };
    window.__ticking = requestAnimationFrame(tick);
  });
  await run();
  const all = await page.evaluate(() => (cancelAnimationFrame(window.__ticking), window.__frames.slice(1)));
  all.sort((a, b) => a - b);
  const at = (share) => Math.round(all[Math.min(all.length - 1, Math.floor(all.length * share))] * 10) / 10;
  console.log(`${label}: p50 ${at(0.5)} p95 ${at(0.95)} max ${at(1)} ms over ${all.length} frames, mounted ${await page.locator(`${canvasSelector} [data-ink-world] [data-ink-block-id]`).count()}`);
};
const box = await page.locator(canvasSelector).first().boundingBox();
const middle = [box.x + box.width / 2, box.y + box.height / 2];
await page.mouse.move(...middle);
await frames("pan", async () => {
  for (let i = 0; i < 90; i++) await page.mouse.wheel(24, 16), await page.waitForTimeout(16);
});
await frames("zoom", async () => {
  await page.keyboard.down(mod === "Meta" ? "Meta" : "Control");
  for (let i = 0; i < 60; i++) await page.mouse.wheel(0, i < 30 ? 30 : -30), await page.waitForTimeout(16);
  await page.keyboard.up(mod === "Meta" ? "Meta" : "Control");
});

await page.locator(canvasSelector).first().focus();
await page.keyboard.press("Shift+1");
await page.waitForTimeout(1000);
await page.keyboard.press("Shift+0");
await page.waitForTimeout(1500);
await page.mouse.move(box.x + 40, box.y + 80);
await page.mouse.down();
await page.mouse.move(box.x + box.width - 60, box.y + box.height - 90, { steps: 8 });
await page.mouse.up();
await page.waitForTimeout(2500);
console.log("selected", (await scene(page))?.selection?.length);
const block = await page.locator(`${canvasSelector} [data-ink-world] [data-ink-block-id][aria-current="true"]`).first().boundingBox().catch(() => null);
if (block) {
  await page.mouse.move(block.x + block.width / 2, block.y + block.height / 2);
  await page.mouse.down();
  await frames("drag selection", async () => {
    for (let i = 1; i <= 90; i++) await page.mouse.move(block.x + block.width / 2 + i * 2, block.y + block.height / 2 + i), await page.waitForTimeout(16);
  });
  started = Date.now();
  await page.mouse.up();
  await page.waitForTimeout(100);
  const marker = (await blocks(page)).length;
  console.log("after drop read ms", Date.now() - started, marker);
}

await page.keyboard.press("Escape");
const text = page.locator(`${canvasSelector} [data-ink-world] [data-ink-block-id^="big-"]`).filter({ hasText: "quick brown fox" }).first();
const at = await text.boundingBox();
await page.mouse.dblclick(at.x + at.width / 2, at.y + at.height / 2);
await page.waitForTimeout(1500);
const editing = await page.locator("[contenteditable=true]").count();
if (editing) {
  const delays = [];
  for (const letter of "latency of typing here") {
    await page.evaluate(() => (window.__typed = new Promise((resolve) => document.addEventListener("input", () => { const sent = performance.now(); requestAnimationFrame(() => requestAnimationFrame(() => resolve(performance.now() - sent))); }, { once: true, capture: true }))));
    await page.keyboard.type(letter);
    delays.push(await page.evaluate(() => window.__typed));
  }
  delays.sort((a, b) => a - b);
  console.log(`typing, input to paint: p50 ${Math.round(delays[delays.length >> 1])} p95 ${Math.round(delays[Math.floor(delays.length * 0.95)])} ms`);
  started = Date.now();
  await page.keyboard.press(`${mod}+Enter`);
  await until(page, (now) => JSON.stringify(now).includes("latency of typing here"), 60000);
  console.log("text commit to scene ms", Date.now() - started);
} else console.log("no editor opened");
console.log("faults", faults.slice(0, 4));
await browser.close();
