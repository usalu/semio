/** 📱️ Probes the packaged CAD editor with desktop mouse and emulated phone touch input. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [stage, expectedRelease, profile] = process.argv.slice(2);
assert.ok(stage && /^[a-f0-9]{12}$/u.test(expectedRelease), "Pass the packed stage and its 12-character release ID");
assert.ok(profile === undefined || profile === "--desktop-only", "Use --desktop-only to run only the desktop profile");
const index = await readFile(join(stage, "index.html"), "utf8");
const release = /\/r\/([a-f0-9]{12})\//u.exec(index)?.[1];
assert.equal(release, expectedRelease, "The stage selects a different release");
const indexSha256 = createHash("sha256").update(index).digest("hex");
const { server, origin } = await serveStaticSite(stage);
const url = `${origin}/?plugin=cad&role=editor&example=default`;
const evidence = { release, indexSha256, origin, cases: [] };
const cases = [
  { name: "desktop", viewport: { width: 1400, height: 900 }, isMobile: false, hasTouch: false, deviceScaleFactor: 1 },
  { name: "phone portrait", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 },
].filter(scenario => profile === undefined || !scenario.isMobile);
const controlPoint = [[0.5, 0.5], [0.35, 0.5], [0.65, 0.5]];
const drawingPoint = [[0.52, 0.65], [0.63, 0.68], [0.45, 0.70], [0.55, 0.52]];

async function press(page, target, touch, candidates = controlPoint) {
  await target.waitFor({ timeout: 8000 });
  await target.scrollIntoViewIfNeeded({ timeout: 8000 });
  const point = await target.evaluate((node, fractions) => {
    const box = node.getBoundingClientRect();
    for (const [horizontal, vertical] of fractions) {
      const x = Math.round(box.x + horizontal * box.width), y = Math.round(box.y + vertical * box.height);
      const top = document.elementFromPoint(x, y);
      if (!top || !node.contains(top)) continue;
      if (top.closest('[data-slot="drag-handle"]')) continue;
      window.__cadResponsivePointer = null;
      document.addEventListener("pointerdown", event => {
        window.__cadResponsivePointer = { type: event.pointerType, trusted: event.isTrusted, hit: event.composedPath().includes(node) };
      }, { capture: true, once: true });
      return { x, y, width: Math.round(box.width), height: Math.round(box.height), top: top.tagName };
    }
    return null;
  }, candidates);
  assert.ok(point, "No candidate point hits the requested visible element");
  if (touch) await page.touchscreen.tap(point.x, point.y);
  else await page.mouse.click(point.x, point.y);
  const received = await page.evaluate(() => window.__cadResponsivePointer);
  assert.deepEqual(received, { type: touch ? "touch" : "mouse", trusted: true, hit: true }, "The browser pointer missed its intended element");
  return { ...point, pointer: received.type };
}

const objectIds = viewport => viewport.evaluate(host => JSON.parse(host.dataset.instancesJson).map(row => row.id).sort());

async function paneToggle(shape, slot, label, evidence) {
  const toggle = shape.locator(`[data-slot="${slot}"] button[data-slot="window-pane-chrome-toggle"][aria-controls]`);
  await toggle.waitFor();
  const snapshot = await toggle.ariaSnapshot();
  evidence[label] = snapshot;
  assert.match(snapshot, new RegExp(`^\\s*- button "[^"\\n]*\\b${label}\\b`, "u"), `The ${label} pane control needs an accessible button name`);
  return toggle;
}

async function smoke(browser, { name, ...emulation }) {
  const context = await browser.newContext({ ...emulation, locale: "en-US" });
  await context.addInitScript(() => localStorage.setItem("ui.chrome.locale", "en"));
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  const faults = [];
  page.on("pageerror", error => faults.push(error.message));
  page.on("crash", () => faults.push("Chrome page crashed"));
  page.on("console", message => {
    if (/guest-panic|actor-trapped|memory access out of bounds/iu.test(message.text())) faults.push(message.text());
  });
  let timedOut = false;
  const deadline = setTimeout(() => {
    timedOut = true;
    void context.close().catch(() => {});
  }, 125000);
  let phase = "navigate to the CAD editor";
  const row = { name, ...emulation };
  try {
    const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 30000 });
    assert.equal(response?.status(), 200);
    assert.match(await page.title(), /\bCAD\b/u);
    const chrome = await page.evaluate(() => ({ visualWidth: Math.round(visualViewport?.width ?? innerWidth), maxTouchPoints: navigator.maxTouchPoints }));
    assert.ok(Math.abs(chrome.visualWidth - emulation.viewport.width) <= 2, `Layout viewport has width ${chrome.visualWidth}`);
    assert.equal(chrome.maxTouchPoints > 0, emulation.hasTouch);
    row.chrome = chrome;

    phase = "show the Shape viewport";
    await page.locator(".semio-world-3d-host[data-instances-json]:visible").first().waitFor({ timeout: 60000 });
    const shape = page.locator("#cad-play-shape");
    const drawing = shape.locator(".semio-world-3d-host[data-instances-json]");
    if (!await drawing.isVisible()) {
      const tab = page.locator('[data-slot="mode-dock-tabs"]').getByRole("tab", { name: "Shape", exact: true }).first();
      row.shapeTab = await press(page, tab, emulation.hasTouch);
    }
    await drawing.waitFor({ timeout: 15000 });
    await page.waitForFunction(() => {
      const host = document.querySelector("#cad-play-shape .semio-world-3d-host[data-instances-json]");
      return host && JSON.parse(host.dataset.instancesJson).length > 0;
    }, undefined, { timeout: 15000 });
    const original = await objectIds(drawing);
    assert.ok(new Set(original).size === original.length);
    row.objects = original.length;

    phase = "open accessible window controls";
    row.paneNames = {};
    const utilities = await paneToggle(shape, "utility-bar-overlay", "Utilities", row.paneNames);
    if (await utilities.getAttribute("aria-expanded") === "true") await press(page, utilities, emulation.hasTouch);
    row.utilities = await press(page, utilities, emulation.hasTouch);
    await utilities.and(page.locator('[aria-expanded="true"]')).waitFor();
    await press(page, utilities, emulation.hasTouch);
    await utilities.and(page.locator('[aria-expanded="false"]')).waitFor();

    phase = "find and open Line through command search";
    const search = await paneToggle(shape, "window-search-overlay", "Search", row.paneNames);
    if (await search.getAttribute("aria-expanded") !== "true") row.search = await press(page, search, emulation.hasTouch);
    const query = shape.locator('[data-slot="window-search-body"]').getByRole("textbox", { name: /Key, value or command/iu });
    await query.fill("line");
    const exactLine = page.locator('[data-slot="search-autocomplete"]').getByRole("option", { name: /^Line(?:\s|$)/u }).first();
    if (!await exactLine.isVisible()) {
      const more = shape.locator('[data-slot="window-search-body"] [data-slot="search-possibles-toggle"][aria-expanded="false"]');
      if (await more.isVisible()) await press(page, more, emulation.hasTouch);
    }
    row.line = await press(page, exactLine, emulation.hasTouch);

    phase = "send a real input to the drawing surface";
    const step = shape.locator('[data-slot="window-tool-step-text"]');
    await step.waitFor();
    const previous = await step.innerText();
    assert.match(previous, /start|first point/iu);
    row.drawing = await press(page, drawing, emulation.hasTouch, drawingPoint);
    await page.waitForFunction(expected => {
      const prompt = document.querySelector('#cad-play-shape [data-slot="window-tool-step-text"]')?.textContent?.trim();
      return prompt && prompt !== expected;
    }, previous.trim(), { timeout: 8000 });
    row.steps = [previous.trim(), (await step.innerText()).trim()];
    assert.match(row.steps[1], /end point/iu);
    assert.deepEqual(await objectIds(drawing), original, "An incomplete Line pick changed the document");
    assert.deepEqual(faults, []);
    row.status = "passed";
  } catch (error) {
    row.status = "failed";
    row.phase = phase;
    row.error = timedOut ? "The case exceeded its 125-second time budget" : error.message.split("\n")[0];
    row.faults = faults;
    process.exitCode = 1;
  } finally {
    clearTimeout(deadline);
    evidence.cases.push(row);
    console.log(JSON.stringify(row));
    await context.close();
  }
}

let browser;
try {
  browser = await chromium.launch({
    channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined),
    headless: true,
    timeout: 15000,
    args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist"],
  });
  for (const scenario of cases) await smoke(browser, scenario);
} finally {
  await browser?.close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  console.log(JSON.stringify(evidence));
}
