import { chromium } from "playwright";
const locale = process.env.LOC ?? "en";
const url = "http://127.0.0.1:61586/?plugin=draw";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale })).newPage();
const log = [];
page.on("console", m => { const t = m.text(); if (!t.startsWith("[DEBUG]")) log.push(m.type() + " " + t.slice(0, 500)); });
page.on("pageerror", e => log.push("pageerror " + e));
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 180000 });
await page.waitForTimeout(6000);
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
Bun.serve({ port: 6190, idleTimeout: 255, async fetch(req) {
  const code = await req.text();
  try { const r = await new AsyncFunction("page", "log", code)(page, log); return new Response(JSON.stringify(r ?? null, null, 1)); }
  catch (e) { return new Response("ERR " + String(e).slice(0, 3000), { status: 500 }); }
} });
console.log("ready");
await new Promise(() => {});
