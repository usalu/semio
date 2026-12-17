/** 🧭️ Opens the Puzzle 2D, 3D and 5D viewers (Storybook stories) and editors (dev serves), checks boot, paint and console errors.
 * Usage: node js12-browser-surfaces.mjs [--storybook http://127.0.0.1:6010/] [--serve2d http://127.0.0.1:6012/] [--serve3d http://127.0.0.1:6013/] [--serve5d http://127.0.0.1:6014/] [--out <dir>]
 * A surface whose URL does not answer is reported "blocked" (not passed). Exit code 1 on any failed or blocked surface.
 * Edit, undo and redo are driven by js12-browser-edit.sh through the repo time-travel scenarios.
 * @see ./js12-browser-edit.sh */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const require = createRequire("/home/deck/semio/package.json");
const { chromium } = require("playwright");

const args = process.argv.slice(2);
const flag = (name, fallback) => { const at = args.indexOf(name); return at >= 0 ? args[at + 1] : fallback; };
const storybook = flag("--storybook", "http://127.0.0.1:6010/");
const serves = { "2d": flag("--serve2d", "http://127.0.0.1:6012/"), "3d": flag("--serve3d", "http://127.0.0.1:6013/"), "5d": flag("--serve5d", "http://127.0.0.1:6014/") };
const out = resolve(flag("--out", join(import.meta.dirname, "🗑️generated", "js12-browser")));
mkdirSync(out, { recursive: true });

const stories = [
  { id: "viewer-2d", title: "🧩️puzzle🩻️2d", name: "Overview Select", ready: '.semio-board-2d-host[data-board-snapshot-parsed="true"]', canvas: '.semio-board-2d-host canvas:not([aria-hidden="true"])' },
  { id: "viewer-3d", title: "🧩️puzzle🧊️3d", name: "Concrete Forest", ready: ".semio-world-3d-host[data-instances-json]", canvas: '.semio-world-3d-host canvas:not([aria-hidden="true"])' },
  { id: "viewer-5d", title: "🧩️puzzle🕐️5d", name: "Concrete Forest", ready: '[data-testid="puzzle5d-timeline-debug"]', canvas: "canvas" },
];
const editors = [
  { id: "editor-2d", url: serves["2d"], ready: "[data-board-snapshot-parsed='true']", canvas: "canvas:not([aria-hidden='true'])" },
  { id: "editor-3d", url: serves["3d"], ready: "[data-instances-json]", canvas: "canvas:not([aria-hidden='true'])" },
  { id: "editor-5d", url: serves["5d"], ready: "[data-board-positions-json]", canvas: "canvas:not([aria-hidden='true'])" },
];
const benign = /Failed to load resource:.*\b40[0-9]\b/i;

/** 🎨️ Counts the distinct colours of a PNG screenshot by decoding it in a scratch page. */
async function distinctColors(scratch, png) {
  return scratch.evaluate(async (base64) => {
    const image = new Image();
    image.src = "data:image/png;base64," + base64;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width; canvas.height = image.height;
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
    const seen = new Set();
    for (let at = 0; at < data.length && seen.size < 64; at += 16) seen.add((data[at] << 16) | (data[at + 1] << 8) | data[at + 2]);
    return seen.size;
  }, png.toString("base64"));
}

async function check(browser, scratch, surface, url) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push("pageerror: " + error.message));
  page.on("console", (message) => { if (message.type() === "error" && !benign.test(message.text())) errors.push("console: " + message.text()); });
  const verdict = { surface: surface.id, url, status: "failed", detail: [] };
  try {
    const reachable = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 30000 }).then((response) => response !== null && response.ok(), () => false);
    if (!reachable) { verdict.status = "blocked"; verdict.detail.push("no answer at " + url); return verdict; }
    await page.waitForSelector(surface.ready, { timeout: 60000 });
    const canvas = page.locator(surface.canvas).first();
    await canvas.waitFor({ state: "visible", timeout: 60000 });
    await page.waitForTimeout(1500);
    const shot = await canvas.screenshot({ path: join(out, surface.id + ".png") });
    const colors = await distinctColors(scratch, shot);
    verdict.detail.push("distinct colours " + colors);
    if (colors < 3) errors.push("canvas looks unpainted (" + colors + " colours)");
    verdict.status = errors.length === 0 ? "passed" : "failed";
    verdict.errors = errors;
  } catch (error) {
    verdict.detail.push(String(error.message ?? error).split("\n")[0]);
    verdict.errors = errors;
    await page.screenshot({ path: join(out, surface.id + "-failure.png") }).catch(() => {});
  } finally {
    await context.close();
  }
  return verdict;
}

const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
const scratch = await (await browser.newContext()).newPage();
const results = [];
const index = await fetch(new URL("index.json", storybook)).then((response) => response.ok ? response.json() : null, () => null);
for (const story of stories) {
  const entry = index && Object.values(index.entries).find((item) => item.title === story.title && item.name === story.name);
  if (!entry) { results.push({ surface: story.id, status: "blocked", detail: ["no story " + story.title + " / " + story.name + " at " + storybook] }); continue; }
  results.push(await check(browser, scratch, story, new URL("iframe.html?id=" + encodeURIComponent(entry.id) + "&viewMode=story", storybook).href));
}
for (const editor of editors) results.push(await check(browser, scratch, editor, editor.url));
await browser.close();
writeFileSync(join(out, "results.json"), JSON.stringify(results, null, 2));
for (const row of results) console.log(row.status.toUpperCase().padEnd(8), row.surface.padEnd(10), [...(row.detail ?? []), ...(row.errors ?? [])].join(" | ").slice(0, 300));
process.exit(results.every((row) => row.status === "passed") ? 0 : 1);
