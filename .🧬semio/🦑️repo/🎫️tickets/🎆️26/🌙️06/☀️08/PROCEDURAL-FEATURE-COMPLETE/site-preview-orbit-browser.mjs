import assert from "node:assert/strict";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { createServer } from "vite";

const root = process.cwd(), generated = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated", pagePath = `${generated}/orbit-fixture.html`, entryPath = `${generated}/orbit-entry.mjs`, cachePath = `${generated}/orbit-vite`;
const preview = "/🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🖼️preview/⚛️.tsx";
mkdirSync(resolve(generated), { recursive: true });
writeFileSync(resolve(pagePath), '<!doctype html><div id="root"></div><script type="module" src="./orbit-entry.mjs"></script>');
writeFileSync(resolve(entryPath), `import React from "react";import {createRoot} from "react-dom/client";import {ExamplePreview} from ${JSON.stringify(preview)};const root=createRoot(document.getElementById("root"));window.showPreview=(locale,variant)=>root.render(React.createElement(ExamplePreview,{variant,locale,label:"Preview"}));window.showPreview("en","generation3d");`);
let server, browser;
try {
  server = await createServer({ configFile: false, root, cacheDir: resolve(cachePath), optimizeDeps: { noDiscovery: true, include: ["react", "react-dom/client", "react/jsx-runtime", "react/jsx-dev-runtime"] }, esbuild: { jsx: "automatic" }, logLevel: "error", server: { host: "127.0.0.1", port: 0 } }); await server.listen();
  browser = await chromium.launch({ headless: true }); const context = await browser.newContext({ hasTouch: true }), page = await context.newPage(), requests = [];
  page.on("pageerror", error => console.error("preview page error", error.message)); page.on("console", message => { if (message.type() === "error") console.error("preview console", message.text()); });
  page.on("request", request => requests.push(request.url()));
  await page.goto(new URL(encodeURI(pagePath), server.resolvedUrls.local[0]).href);
  const slider = page.getByRole("slider", { name: "View rotation" }); await slider.waitFor({ timeout: 5000 }); await page.waitForLoadState("networkidle"); const initialRequests = requests.length;
  for (const name of ["Column height", "Profile radius", "Number of sides"]) assert.equal(await page.getByRole("slider", { name }).count(), 1);
  const polygons = () => page.locator("svg polygon").evaluateAll(nodes => nodes.map(node => node.getAttribute("points")));
  const initial = await polygons(); await slider.focus(); await page.keyboard.press("ArrowRight"); assert.equal(await slider.inputValue(), "1"); assert.equal(await slider.getAttribute("aria-valuetext"), "1 degree"); assert.notDeepEqual(await polygons(), initial);
  const svg = page.locator("svg"), box = await svg.boundingBox(); assert.ok(box); await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.down(); await page.mouse.move(box.x + box.width / 2 + 40, box.y + box.height / 2, { steps: 4 }); await page.mouse.up(); assert.equal(await slider.inputValue(), "41");
  const cdp = await context.newCDPSession(page), x = box.x + box.width / 2, y = box.y + box.height / 2;
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] }); await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + 30, y }] }); await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  assert.equal(await slider.inputValue(), "71");
  await slider.focus(); await page.keyboard.press("End"); assert.equal(await slider.inputValue(), "180");
  const bounded = () => svg.evaluate(element => { const outer = element.getBoundingClientRect(); return [...element.querySelectorAll("polygon")].every(node => { const box = node.getBoundingClientRect(); return box.left >= outer.left - 1 && box.right <= outer.right + 1 && box.top >= outer.top - 1 && box.bottom <= outer.bottom + 1; }); }); assert.equal(await bounded(), true);
  for (const [name, key] of [["Column height", "Home"], ["Profile radius", "End"], ["Number of sides", "Home"], ["View rotation", "Home"], ["Column height", "End"], ["Profile radius", "Home"], ["Number of sides", "End"], ["View rotation", "End"]]) { await page.getByRole("slider", { name }).focus(); await page.keyboard.press(key); assert.equal(await bounded(), true); }
  await page.evaluate(() => window.showPreview("de", "generation3d")); await page.getByRole("slider", { name: "Ansicht drehen" }).waitFor();
  await page.evaluate(() => window.showPreview("en", "generation2d")); await page.getByRole("slider", { name: "Width" }).waitFor(); assert.equal(await page.getByRole("slider", { name: "View rotation" }).count(), 0);
  assert.deepEqual(requests.slice(initialRequests), []); console.log("Chromium orbit: keyboard, mouse, touch, bilingual labels, bounded SVG, 2D and no downloads passed");
} finally { await browser?.close(); await server?.close(); rmSync(resolve(pagePath), { force: true }); rmSync(resolve(entryPath), { force: true }); rmSync(resolve(cachePath), { recursive: true, force: true }); }
