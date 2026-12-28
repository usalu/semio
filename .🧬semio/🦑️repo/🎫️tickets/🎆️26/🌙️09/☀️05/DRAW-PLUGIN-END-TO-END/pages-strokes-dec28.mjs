import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const [origin, countText, channel, tracePath] = process.argv.slice(2);
const count = Number(countText);
assert(origin && Number.isSafeInteger(count) && count > 0);
const pointsPerStroke = Number(process.env.SEMIO_PAGES_STROKE_POINTS ?? "9");
assert(Number.isSafeInteger(pointsPerStroke) && pointsPerStroke >= 2 && pointsPerStroke <= 128);
const verifyReload = process.env.SEMIO_PAGES_STROKE_RELOAD === "1";
const backend = process.env.SEMIO_PAGES_GPU ?? "software";
assert(["software", "native"].includes(backend));
const scopeProbe = process.env.SEMIO_PAGES_SCOPE_PROBE;
assert(scopeProbe === undefined || ["control", "canvas"].includes(scopeProbe));
const browser = await chromium.launch({
  channel,
  args: backend === "software"
    ? ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"]
    : ["--enable-unsafe-webgpu"],
});
const page = await browser.newPage({ locale: "en", viewport: { width: 1440, height: 900 }, serviceWorkers: scopeProbe === undefined ? "allow" : "block" });
let scopeProbeLoaded = false;
if (scopeProbe !== undefined) {
  await page.route("**/assets/chunk-DP6JzImh.js", async route => {
    const response = await route.fetch();
    const source = await response.text();
    const scope = "O4(ce.uiScope),E);const xe=await l";
    assert(source.includes(scope));
    const canvas = '{kind:"partial",windowBodies:["drawing.play.composite"],panelBodies:[]}';
    const narrowed = `(g.action==="canvasPointerMove" ? ${canvas} : O4(ce.uiScope)),E);const xe=await l`;
    const body = scopeProbe === "canvas" ? source.replace(scope, narrowed) : source;
    scopeProbeLoaded = true;
    await route.fulfill({ response, body });
  });
}
page.setDefaultTimeout(10000);
const errors = new Set();
page.on("pageerror", error => errors.add(String(error)));
page.on("console", message => {
  const value = message.text();
  if (message.type() === "error" || value.includes("refused: dispatch-failed")) errors.add(value);
});

try {
  await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw", undefined, { timeout: 90000 });
  const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });

  const pencil = page.locator('[id="pencil"]');
  if (!(await pencil.isVisible())) await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click();
  const drawing = page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first();
  if (!(await pencil.isVisible()) && await drawing.isVisible()) await drawing.click();
  await pencil.waitFor({ state: "visible" });

  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
  if (!(await status.isVisible())) await engagement.click();
  await status.filter({ hasText: /^0 layers?\b/ }).waitFor({ state: "visible" });
  const bounds = await canvas.boundingBox();
  assert(bounds?.width && bounds?.height);

  if (tracePath) await page.evaluate(() => {
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_HOP_TRACE", "1");
    window.dispatchEvent(new Event("semio-runtime-diagnostics-changed"));
  });
  const runtime = await page.evaluate(async direct => {
    const adapter = await navigator.gpu?.requestAdapter().catch(() => undefined);
    const info = adapter?.info;
    return {
      release: direct ? null : await fetch("semio-release.json").then(response => response.json()).then(release => release.version),
      viewport: [innerWidth, innerHeight, devicePixelRatio],
      gpu: info ? { vendor: info.vendor, architecture: info.architecture, fallback: info.isFallbackAdapter } : null,
    };
  }, scopeProbe !== undefined);
  const samples = [];
  const frames = [];
  const trace = [];
  for (let stroke = 0; stroke < count; stroke++) {
    if (await pencil.getAttribute("aria-pressed") !== "true") await pencil.click();
    const x = bounds.x + bounds.width * (0.32 + (stroke % 12) * 0.024);
    const y = bounds.y + bounds.height * (0.28 + (Math.floor(stroke / 12) % 8) * 0.035);
    await page.mouse.move(x, y);
    await page.mouse.down();
    for (let point = 1; point < pointsPerStroke; point++) {
      const row = Math.floor(point / 12);
      const column = row % 2 === 0 ? point % 12 : 11 - point % 12;
      await page.mouse.move(x + column * 2.5, y + row * 4 + Math.sin(point * 0.6) * 8);
    }
    await page.evaluate(({ expected, tracing }) => {
      const selector = '[id="drawing-composite"] [data-slot="engagement-status"]';
      const track = document.querySelector(selector)?.parentElement;
      if (!track) throw Error("Draw layer status disappeared before stroke");
      let pointerUp;
      const observation = new Promise((resolve, reject) => {
        const finish = () => {
          const count = Number(document.querySelector(selector)?.textContent?.match(/^(\d+) layers?\b/)?.[1]);
          if (pointerUp === undefined || count !== expected) return;
          observer.disconnect();
          const published = performance.now();
          requestAnimationFrame(() => {
            const frame = performance.now();
            clearTimeout(timeout);
            const spans = tracing ? performance.getEntriesByType("measure").filter(entry => (
              entry.name.startsWith("semio.hop.") && entry.startTime + entry.duration >= pointerUp && entry.startTime <= frame
            )).map(({ name, startTime, duration, detail }) => ({ name, startTime, duration, detail })) : [];
            resolve({ pointerUp, published, frame, spans });
          });
        };
        const release = () => {
          pointerUp = performance.now();
          finish();
        };
        const observer = new MutationObserver(finish);
        const timeout = setTimeout(() => {
          observer.disconnect();
          window.removeEventListener("pointerup", release, true);
          reject(Error(`Layer count did not reach ${expected}`));
        }, 10000);
        observer.observe(track, { childList: true, subtree: true, characterData: true });
        window.addEventListener("pointerup", release, { capture: true, once: true });
      });
      window.__drawStrokeObservation = observation;
    }, { expected: stroke + 1, tracing: Boolean(tracePath) });
    await page.mouse.up();
    const observation = await page.evaluate(() => window.__drawStrokeObservation);
    samples.push(Math.round(observation.published - observation.pointerUp));
    frames.push(Math.round(observation.frame - observation.pointerUp));
    if (tracePath) trace.push({ stroke: stroke + 1, ...observation });
    if ((stroke + 1) % 10 === 0) console.log("[draw-strokes] " + (stroke + 1));
  }
  if (verifyReload) {
    await page.locator('[data-semio-save-state="saved"]').first().waitFor({ state: "attached", timeout: 90000 });
    await page.reload({ waitUntil: "domcontentloaded" });
    await canvas.waitFor({ state: "visible", timeout: 90000 });
    if (!(await status.isVisible())) await engagement.click();
    await page.waitForFunction(expected => {
      const status = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]');
      return Number(status?.textContent?.match(/^(\d+) layers?\b/)?.[1]) === expected;
    }, count, { timeout: 90000 });
  }
  assert.equal(errors.size, 0, [...errors].join("\n"));
  const describe = values => {
    const sorted = [...values].sort((a, b) => a - b);
    const percentile = fraction => sorted[Math.ceil(count * fraction) - 1];
    return { p50: percentile(0.5), p95: count >= 20 ? percentile(0.95) : null, max: sorted.at(-1) };
  };
  const report = {
    origin, count, backend, browser: browser.version(), ...runtime,
    ...(scopeProbe === undefined ? {} : { scopeProbe, scopeProbeLoaded }),
    tracing: Boolean(tracePath), pointsPerStroke, verifiedReload: verifyReload,
    commitMs: describe(samples), nextFrameMs: describe(frames),
  };
  if (tracePath) await writeFile(tracePath, JSON.stringify({ ...report, trace }, null, 2));
  console.log(JSON.stringify(report));
  if (scopeProbe !== undefined) assert(scopeProbeLoaded);
} catch (error) {
  console.error(JSON.stringify({ errors: [...errors] }));
  throw error;
} finally {
  await browser.close();
}
