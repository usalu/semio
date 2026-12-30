/** ⏲️ Measures ready and completed canvas draw times for an exact IFC build. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { performance } from "node:perf_hooks";
import { chromium } from "playwright";

const [checkout, fixture] = process.argv.slice(2);
assert.ok(checkout && fixture);
const large = fixture === "--large";
const phaseDetails = process.argv.includes("--phases");
const once = process.argv.includes("--once");
const profileImport = process.argv.includes("--profile-import");
assert.ok(!profileImport || once, "Profile one cold import at a time");
const vector = large ? (await import("./ifc-large-preview.json", { with: { type: "json" } })).default : undefined;
const bytes = large ? await (await import("./ifc-large-preview-fixture.ts")).makeIfcLargePreviewFixture() : await readFile(fixture);
const filename = large ? "many-beams.ifc" : basename(fixture);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(resolve(checkout));
let browser;
try {
  browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  page.setDefaultTimeout(large ? 90_000 : 15_000);
  const profiler = profileImport ? await page.context().newCDPSession(page) : undefined;
  if (profiler) {
    await profiler.send("Profiler.enable");
    await profiler.send("Profiler.setSamplingInterval", { interval: 1000 });
  }
  await page.addInitScript(() => {
    window.ifcObservedFrame = { count: 0, timestamp: 0, draw: "" };
    let pending = false;
    const mark = (canvas, draw) => {
      if (canvas.id !== "view" || pending) return;
      pending = true;
      requestAnimationFrame(() => {
        pending = false;
        window.ifcObservedFrame = { count: window.ifcObservedFrame.count + 1, timestamp: performance.now(), draw };
      });
    };
    const context = CanvasRenderingContext2D.prototype;
    const draw = context.drawImage;
    const fill = context.fill;
    context.drawImage = function (...args) {
      const result = Reflect.apply(draw, this, args);
      mark(this.canvas, "composite");
      return result;
    };
    context.fill = function (...args) {
      const result = Reflect.apply(fill, this, args);
      mark(this.canvas, "direct");
      return result;
    };
  });
  const retained = [];
  for (let attempt = 0; attempt < (once ? 1 : large ? 3 : 4); attempt++) {
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    const input = page.locator("#file");
    await input.waitFor({ state: "visible" });
    await page.waitForFunction(() => typeof document.querySelector("#file")?.onchange === "function" && !document.querySelector("#loader-status")?.textContent);
    const observedBeforeImport = await page.evaluate(async () => {
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      return window.ifcObservedFrame.count;
    });
    if (phaseDetails) await page.evaluate(() => {
      const file = document.querySelector("#file");
      const status = document.querySelector("#status");
      const timing = { start: 0, stages: [] };
      const observer = new MutationObserver(() => {
        if (!timing.start || timing.stages.length >= 128) return;
        const label = status.textContent.split(" · ", 1)[0].trim();
        if (label && label !== timing.stages.at(-1)?.label) timing.stages.push({ label, ms: performance.now() - timing.start });
      });
      file.addEventListener("change", () => { timing.start = performance.now(); }, { once: true, capture: true });
      window.ifcReadTiming = { timing, stop: () => observer.disconnect() };
      observer.observe(status, { subtree: true, childList: true, characterData: true });
    });
    await profiler?.send("Profiler.start");
    const timer = performance.now();
    await input.setInputFiles({ name: filename, mimeType: "application/x-ifc", buffer: bytes });
    try {
      await page.waitForFunction(() => /^Ready/.test(document.querySelector("#status")?.textContent ?? "") && !document.querySelector("#export").disabled);
      await page.waitForFunction(prior => window.ifcObservedFrame.count > prior && document.querySelector("#frame-controls").hidden, observedBeforeImport);
      if (large) assert.equal(await page.evaluate(() => window.ifcObservedFrame.draw), "composite");
    } catch (error) {
      const evidence = await page.evaluate(() => ({
        status: document.querySelector("#status")?.textContent,
        exportDisabled: document.querySelector("#export")?.disabled,
        observedFrames: window.ifcObservedFrame.count,
      }));
      throw new Error("IFC load or publication failed on attempt " + attempt + ": " + JSON.stringify(evidence), { cause: error });
    }
    const importMs = performance.now() - timer;
    if (profiler) {
      const { profile } = await profiler.send("Profiler.stop");
      const frames = new Map(profile.nodes.map(({ id, callFrame }) => [id, callFrame]));
      const self = new Map();
      for (const [index, id] of profile.samples.entries()) {
        const { functionName, url, lineNumber, columnNumber } = frames.get(id);
        const source = URL.canParse(url) ? new URL(url).pathname : url || "(runtime)";
        const frame = functionName + " " + source + ":" + (lineNumber + 1) + ":" + (columnNumber + 1);
        self.set(frame, (self.get(frame) ?? 0) + profile.timeDeltas[index] / 1000);
      }
      const top = [...self].sort((a, b) => b[1] - a[1]).slice(0, 25);
      console.log(JSON.stringify({ importProfileSamples: profile.samples.length, selfMs: top.map(([frame, ms]) => [frame, Number(ms.toFixed(2))]) }));
    }
    const phases = phaseDetails ? await page.evaluate(() => {
      const { timing, stop } = window.ifcReadTiming;
      stop();
      return { milestones: timing.stages.map(({ label, ms }) => [label, Number(ms.toFixed(2))]),
        observedCanvasDrawMs: Number((window.ifcObservedFrame.timestamp - timing.start).toFixed(2)) };
    }) : undefined;
    const orbitMs = await page.evaluate(async ({ large, once }) => {
      const orbit = document.querySelector("#right");
      const samples = [];
      const finished = () => document.querySelector("#frame-controls").hidden;
      const nextFrame = () => new Promise(resolve => requestAnimationFrame(resolve));
      for (let index = 0; index < (once ? 3 : large ? 6 : 12); index++) {
        await nextFrame();
        await nextFrame();
        const prior = window.ifcObservedFrame.count;
        const start = performance.now();
        orbit.click();
        while ((window.ifcObservedFrame.count === prior || !finished()) && performance.now() - start < (large ? 25_000 : 8000)) await nextFrame();
        if (window.ifcObservedFrame.count === prior || !finished()) throw new Error("Orbit did not complete its frame");
        if (large && window.ifcObservedFrame.draw !== "composite") throw new Error("The large orbit did not use an offscreen frame");
        samples.push(window.ifcObservedFrame.timestamp - start);
      }
      return samples;
    }, { large, once });
    if (once || attempt) retained.push({ importMs, orbitMs, phases });
  }
  const summarize = values => {
    const ordered = values.toSorted((a, b) => a - b);
    return { median: Number(ordered[Math.floor(ordered.length / 2)].toFixed(2)), maximum: Number(ordered.at(-1).toFixed(2)), count: ordered.length };
  };
  console.log(JSON.stringify({ fixture: filename, bytes: bytes.length, ...(once ? { coldTrial: true } : {}), ...(vector ? { expectedTriangles: vector.occurrences * vector.trianglesPerOccurrence } : {}), readyAndCompletedCanvasMs: summarize(retained.map(sample => sample.importMs)), orbitToCompletedCanvasMs: summarize(retained.flatMap(sample => sample.orbitMs)), ...(phaseDetails ? { imports: retained.map(sample => sample.phases) } : {}) }));
} finally {
  await browser?.close();
  await closeStaticSite(server);
}
