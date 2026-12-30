/** ⏱️ Measures cold and warm startup, then pans, zooms, drags and draws in the 5,000-block native archive. */
import { statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { scaleArchiveFile, scaleArchiveRecipe } from "./🐍️archive-5000.mjs";
import { act, blocks, canvasBox, canvasSelector, drag, journey, mod, openFile, ready, scene, spot, until, url, utility } from "./🐍️journey-lib.mjs";

const { count } = scaleArchiveRecipe;
const documentBytes = statSync(scaleArchiveFile).size;

const BOOT_MARKS = () => {
  const marks = (window.__boot = {});
  const look = () => {
    if (!marks.shell && document.querySelector("[data-semio-os-ready]")) marks.shell = performance.now();
    if (!marks.interactive && marks.shell && document.querySelector("[data-ink-block-id]") && document.querySelector("[data-ink-insert-button]")) marks.interactive = performance.now();
    if (!marks.interactive) requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
};

async function load(context, page, run) {
  let bytes = 0;
  let requests = 0;
  const pending = [];
  const measure = (request) => {
    requests += 1;
    pending.push(request.sizes().then((sizes) => (bytes += sizes.responseBodySize + sizes.responseHeadersSize), () => {}));
  };
  context.on("requestfinished", measure);
  await run();
  await ready(page);
  await page.waitForFunction(() => window.__boot.interactive, undefined, { timeout: 60000 });
  await page.waitForLoadState("networkidle");
  await Promise.all(pending);
  context.off("requestfinished", measure);
  const marks = await page.evaluate(() => ({ ...window.__boot, firstContentfulPaint: performance.getEntriesByName("first-contentful-paint")[0]?.startTime }));
  return { interactiveMs: Math.round(marks.interactive), shellMs: Math.round(marks.shell), firstContentfulPaintMs: Math.round(marks.firstContentfulPaint ?? 0), requests, transferredBytes: bytes };
}

const startFrames = (page) =>
  page.evaluate(() => {
    const record = (window.__perf = { frames: [], long: [], input: [], running: true });
    record.observer = new PerformanceObserver((list) => record.long.push(...list.getEntries().map((entry) => Math.round(entry.duration))));
    record.observer.observe({ entryTypes: ["longtask"] });
    record.listener = (event) => requestAnimationFrame(() => setTimeout(() => record.input.push(performance.now() - event.timeStamp), 0));
    window.addEventListener("pointermove", record.listener, true);
    let last = performance.now();
    const tick = (now) => {
      record.frames.push(now - last);
      last = now;
      if (record.running) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });

const stopFrames = (page) =>
  page.evaluate(() => {
    const record = window.__perf;
    record.running = false;
    record.observer.disconnect();
    window.removeEventListener("pointermove", record.listener, true);
    const quantiles = (values) => {
      const sorted = [...values].sort((a, b) => a - b);
      const at = (q) => Math.round((sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))] ?? 0) * 10) / 10;
      return { n: sorted.length, p50: at(0.5), p95: at(0.95), max: at(1) };
    };
    return { ...quantiles(record.frames.slice(1)), inputToPaint: quantiles(record.input), longTasks: record.long.length, longestTaskMs: Math.max(0, ...record.long) };
  });

const domState = (page) => page.evaluate((selector) => ({ mounted: document.querySelector(selector)?.querySelectorAll("[data-ink-block-id]").length, elements: document.getElementsByTagName("*").length, heapMb: Math.round((performance.memory?.usedJSHeapSize ?? 0) / 1048576) }), canvasSelector);

async function moveFor(page, from, steps, dx, dy) {
  for (let index = 1; index <= steps; index += 1) {
    await page.mouse.move(from.x + index * dx, from.y + index * dy);
    await page.waitForTimeout(16);
  }
}

const report = await journey(`perf-${count}`, async (unused, { check, shot, out, context }) => {
  const results = { url, count, at: new Date().toISOString() };
  const record = () => writeFileSync(join(out, "perf.json"), JSON.stringify(results, null, 2));
  await context.addInitScript(BOOT_MARKS);
  const page = await context.newPage();
  results.cold = await load(context, page, () => page.goto(url));
  results.warm = await load(context, page, () => page.reload());
  check("cold start is interactive within 5 s on localhost", results.cold.interactiveMs <= 5000, results.cold);
  check("warm start is interactive within 3 s on localhost", results.warm.interactiveMs <= 3000, results.warm);
  check("a warm start transfers under 10% of a cold one", results.warm.transferredBytes < results.cold.transferredBytes * 0.1, [results.warm.transferredBytes, results.cold.transferredBytes]);

  results.documentBytes = documentBytes;
  const started = Date.now();
  await openFile(page, scaleArchiveFile);
  const loaded = await until(page, (all) => all.length === count, 180_000);
  results.loadMs = Date.now() - started;
  check(`${count} blocks load through Open`, loaded.length === count, { got: loaded.length, ms: results.loadMs, bytes: documentBytes });
  if (loaded.length !== count) {
    record();
    return;
  }
  results.afterLoad = await domState(page);
  results.sceneBytes = (await scene(page))?.bytes;
  check("only blocks near the viewport are mounted", results.afterLoad.mounted < count / 4, results.afterLoad);
  await shot(page, "loaded");

  const box = await canvasBox(page);
  const middle = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  await page.mouse.move(middle.x, middle.y);
  await startFrames(page);
  for (let i = 0; i < 90; i++) {
    await page.mouse.wheel(i < 45 ? 60 : -60, i < 45 ? 40 : -40);
    await page.waitForTimeout(16);
  }
  results.pan = await stopFrames(page);

  await startFrames(page);
  await page.keyboard.down(mod);
  for (let i = 0; i < 80; i++) {
    await page.mouse.wheel(0, i < 40 ? 24 : -24);
    await page.waitForTimeout(16);
  }
  await page.keyboard.up(mod);
  results.zoom = await stopFrames(page);
  results.afterZoom = await domState(page);

  await act(page, "setCamera", { x: 0, y: 0, zoom: 0.25 });
  await page.waitForTimeout(3000);
  await drag(page, { x: box.x + 4, y: box.y + 4 }, { x: box.x + box.width * 0.85, y: box.y + box.height * 0.85 }, { steps: 8 });
  await page.waitForTimeout(3000);
  const selected = (await scene(page))?.selection ?? [];
  results.selected = selected.length;
  const id = selected[0] ?? loaded[0].id;
  const handle = await page.locator(`${canvasSelector} [data-ink-block-id="${id}"]`).first().boundingBox();
  if (handle) {
    const before = (await blocks(page)).find((b) => b.id === id);
    const start = { x: handle.x + handle.width / 2, y: handle.y + handle.height / 2 };
    await page.mouse.move(start.x, start.y);
    await page.mouse.down();
    await startFrames(page);
    await moveFor(page, start, 60, 3, 2);
    results.drag = await stopFrames(page);
    const commit = Date.now();
    await page.mouse.up();
    await until(page, (all) => all.find((b) => b.id === id)?.x !== before.x, 30000);
    results.dragCommitMs = Date.now() - commit;
  }
  await shot(page, "dragged");

  await page.keyboard.press("Escape");
  await utility(page, "Pencil", "Stift");
  const from = await spot(page, 0.2, 0.5);
  const strokes = (await blocks(page)).filter((b) => b.kind === "stroke").length;
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await startFrames(page);
  await moveFor(page, from, 90, 5, 1);
  results.pencil = await stopFrames(page);
  await page.mouse.up();
  check("the pencil stroke is stored", (await until(page, (all) => all.filter((b) => b.kind === "stroke").length > strokes, 30000)).filter((b) => b.kind === "stroke").length === strokes + 1);
  results.end = await domState(page);

  for (const label of ["pan", "zoom", "drag", "pencil"]) check(`${label} p95 frame under 16.7 ms`, results[label] && results[label].p95 <= 16.8, results[label]);
  for (const label of ["drag", "pencil"]) check(`${label} input to paint p95 within one frame plus one`, results[label] && results[label].inputToPaint.p95 <= 33.4, results[label]?.inputToPaint);
  check("at least 200 blocks in the drag", results.selected >= 200, results.selected);
  record();
  console.log(JSON.stringify(results));
}, { boot: false });
process.exitCode = report.failed || report.faults.length ? 1 : 0;
