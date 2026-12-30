import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { chromium, firefox, webkit, expect } from "@playwright/test";
import { publishBrowserProof } from "./browser-proof.mjs";
import { firefoxAppDataV1 } from "./poc-firefox-app-data.mjs";
import { verticalPanGesture } from "./preview-vertical-pan.mjs";
import { responseEvidence, declaredTotal, resourceTimingEvidence } from "./preview-response-evidence.mjs";
import manifest from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🔣️.json" with { type: "json" };

import graphLocales from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🧪️tests/🧫️fixtures/preview-locales.json" with { type: "json" };

async function previewLandingLabels(page, labels) {
  await expect(page.getByText(labels.previewLead, { exact: true })).toBeVisible();
  await expect(page.getByRole("list", { name: labels.previews, exact: true })).toBeVisible();
  await expect(page.getByText(labels.lead, { exact: true })).toHaveCount(0);
}

const generated = resolve(import.meta.dirname, "🗑️generated");
const source = resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🖼️preview/⚛️.tsx");
const candidate = join(generated, "preview-lean-28");
const available = existsSync(join(candidate, "🔣️site.json")) ? candidate : undefined;
const staged = process.argv[2] ? resolve(process.argv[2]) : available;
const mount = process.argv[3] ?? "/";
const expectDescriptions = process.argv.slice(5).includes("--descriptions");
const expectReset = process.argv.slice(5).includes("--reset");
const expectLandingLabels = process.argv.slice(5).includes("--preview-labels");
const selfContained = process.argv.slice(5).includes("--self-contained");
const expectVerticalPan = process.argv.slice(5).includes("--vertical-pan");
const expectPinchZoom = process.argv.slice(5).includes("--pinch-zoom");
const expectTouchOrbit = process.argv.slice(5).includes("--touch-orbit");
const expectGraphLocales = process.argv.slice(5).includes("--graph-locales");
const expectAnnouncements = process.argv.slice(5).includes("--geometry-announcements");
const expectContrast = process.argv.slice(5).includes("--legible-values");
const expectOrbitRelease = process.argv.slice(5).includes("--orbit-release");
const expectTilt = process.argv.slice(5).includes("--tilt");
const expectDrawingScale = process.argv.slice(5).includes("--drawing-scale");
const useFirefox = process.argv.slice(5).includes("--firefox");
const useWebkit = process.argv.slice(5).includes("--webkit");
const darkPreference = process.argv.slice(5).includes("--dark-preference");
const focusIndicator = process.argv.slice(5).includes("--focus-indicator");
const freshEnglish = process.argv.slice(5).includes("--fresh-english");
assert(!focusIndicator || freshEnglish, "Focus indicator proof requires --fresh-english.");
assert(!(freshEnglish && (useFirefox || useWebkit)), "The fresh-language proof uses Chromium.");
assert(!(useFirefox && useWebkit), "Choose one browser engine.");
const engine = useFirefox ? "firefox" : useWebkit ? "webkit" : "chromium";
assert(!(engine !== "chromium" && (expectTouchOrbit || expectOrbitRelease || expectPinchZoom || expectVerticalPan)), "CDP touch is Chromium-only.");
const sharedRoot = process.argv[4] ? resolve(process.argv[4]) : staged && join(staged, "..");
assert(/^\/(?:[a-z0-9-]+\/)*$/u.test(mount));
if (mount !== "/") assert(staged && typeof Bun !== "undefined");
await mkdir(generated, { recursive: true });
const root = await mkdtemp(join(generated, "pv-"));
let closeServer, browser, base;
try {
  let listing;
  if (staged) {
    listing = JSON.parse(await readFile(join(staged, "🔣️site.json"), "utf8"));
    assert.equal(listing.trial, true);
    for (const editor of manifest.editors) assert.equal(listing.availability[editor.variant], false);
  } else {
    await writeFile(join(root, "index.html"), `<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Example previews</title><style>body{margin:0;font:1rem system-ui}main{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,360px),1fr));gap:16px;padding:8px}article{min-width:0}svg{display:block;width:100%;height:auto}fieldset{display:grid}label{min-height:44px;display:grid;align-items:center;gap:12px;grid-template-columns:auto 1fr auto}input{width:100%;min-width:0}</style><main></main><script type="module" src="/entry.tsx"></script>`);
    await writeFile(join(root, "entry.tsx"), `
    import {createRoot} from "react-dom/client";
    import {ExamplePreview} from ${JSON.stringify(source)};
    const locale = new URLSearchParams(location.search).get("locale") === "de" ? "de" : "en";
    document.documentElement.lang = locale;
    createRoot(document.querySelector("main")!).render(<>
      <article><ExamplePreview variant="generation2d" label="Drawing preview" locale={locale}/></article>
      <article><ExamplePreview variant="generation3d" label="Column preview" locale={locale}/></article>
    </>);
    `);
  }
  if (staged && typeof Bun !== "undefined") {
    const files = new Set(["🔣️site.json", ...listing.files.map(({ path }) => path)]);
    const server = Bun.serve({
      hostname: "127.0.0.1", port: 0,
      fetch(request) {
        const { pathname } = new URL(request.url);
        if (!pathname.startsWith(mount)) {
          if (selfContained) return new Response("Missing", { status: 404 });
          const shared = decodeURIComponent(pathname.slice(1));
          if (!shared.startsWith("🖼️assets/") || !files.has(shared)) return new Response("Missing", { status: 404 });
          const deployed = join(sharedRoot, shared);
          assert(readFileSync(deployed).equals(readFileSync(join(staged, shared))), `Different Pages root asset: ${shared}`);
          return new Response(Bun.file(deployed));
        }
        const path = decodeURIComponent(pathname.slice(mount.length)) || "index.html";
        return files.has(path) ? new Response(Bun.file(join(staged, path))) : new Response("Missing", { status: 404 });
      },
    });
    base = server.url.href.replace(/\/$/u, "");
    closeServer = () => server.stop(true);
  } else {
    const { build, preview } = await import("vite");
    const config = { root, configFile: false, cacheDir: join(root, "cache"), esbuild: { jsx: "automatic" }, logLevel: "error", build: { outDir: staged ?? join(root, "dist") }, preview: { host: "127.0.0.1", port: 0 } };
    if (!staged) await build(config);
    const server = await preview(config);
    base = `http://127.0.0.1:${server.httpServer.address().port}`;
    closeServer = () => new Promise((done, fail) => server.httpServer.close((error) => error ? fail(error) : done()));
  }
  const launch = useFirefox ? await firefoxAppDataV1(root) : useWebkit ? {} : { args: ["--disable-gpu"] };
  browser = await (useFirefox ? firefox : useWebkit ? webkit : chromium).launch({ downloadsPath: join(root, "downloads"), ...launch });
  if (freshEnglish) {
    assert(staged && listing, "The fresh-language proof requires a staged preview build.");
    const page = await browser.newPage({ locale: "fr-CA", viewport: { width: focusIndicator ? 320 : 390, height: 844 }, isMobile: true, hasTouch: true });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
    page.on("response", response => { if (response.status() >= 400) errors.push(response.status() + " " + response.url()); });
    assert.equal((await page.goto(base + mount)).status(), 200);
    await expect(page.getByRole("radio", { name: "English", exact: true })).toBeVisible();
    await expect(page.getByRole("radio", { name: "Deutsch", exact: true })).toBeVisible();
    await expect(page.getByRole("link", { name: "Open Procedural 2D" })).toHaveCount(0);
    const english = page.getByRole("radio", { name: "English", exact: true });
    if (focusIndicator) { await english.focus(); await english.press("Space"); } else await english.click();
    if (focusIndicator) {
      const heading = page.getByRole("heading", { level: 1 });
      await expect(heading).toBeFocused();
      const style = await heading.evaluate(element => { const css = getComputedStyle(element), bounds = element.getBoundingClientRect(); return { outlineStyle: css.outlineStyle, outlineWidth: css.outlineWidth, outlineColor: css.outlineColor, left: bounds.left, right: bounds.right }; });
      assert.equal(style.outlineStyle, "solid");
      assert(parseFloat(style.outlineWidth) >= 2);
      assert(style.left >= 0 && style.right <= 320);
      await publishBrowserProof(staged, { "preview-language-focus.png": await page.screenshot(), "preview-language-focus.json": JSON.stringify({ build: listing.build, mount, viewport: 320, style }) + "\n" });
    }
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    if (expectLandingLabels) await previewLandingLabels(page, manifest.labels.en);
    const cards = manifest.editors.map(editor => page.getByRole("region", { name: editor.name.en, exact: true }));
    const width = cards[0].getByRole("slider", { name: "Width", exact: true });
    const sides = cards[1].getByRole("slider", { name: "Number of sides", exact: true });
    const rectangle = cards[0].getByRole("img", { name: manifest.editors[0].preview.en }).locator('rect[fill="none"]');
    const polygons = cards[1].getByRole("img", { name: manifest.editors[1].preview.en }).locator("polygon");
    await expect(width).toHaveValue("30"); await expect(sides).toHaveValue("6");
    await width.press("ArrowRight"); await sides.press("ArrowRight");
    await expect(width).toHaveValue("31"); await expect(rectangle).toHaveAttribute("width", expectDrawingScale ? "69.75" : "186");
    await expect(sides).toHaveValue("7"); await expect.poll(async () => (await polygons.last().getAttribute("points")).split(" ").length).toBe(7);
    const tilt = expectTilt ? cards[1].getByRole("slider", { name: "View tilt", exact: true }) : undefined;
    if (tilt) {
      await expect(tilt).toHaveValue("0");
      const untilted = await polygons.last().getAttribute("points");
      await tilt.press("Home");
      await expect(tilt).toHaveValue("-20");
      await expect(polygons.last()).not.toHaveAttribute("points", untilted);
    }
    const images = {};
    for (const [index, card] of cards.entries()) images[`preview-${index + 2}d-${focusIndicator ? "language-focus" : "english-fresh"}.png`] = await card.screenshot();
    for (const card of cards) await card.getByRole("button", { name: "Reset preview", exact: true }).press("Enter");
    await expect(width).toHaveValue("30"); await expect(rectangle).toHaveAttribute("width", expectDrawingScale ? "67.5" : "180");
    await expect(sides).toHaveValue("6"); await expect.poll(async () => (await polygons.last().getAttribute("points")).split(" ").length).toBe(6);
    if (tilt) await expect(tilt).toHaveValue("0");
    assert.deepEqual(errors, []);
    assert.deepEqual(JSON.parse(await readFile(join(staged, "🔣️site.json"), "utf8")), listing);
    const evidence = await publishBrowserProof(staged, { ...images, [focusIndicator ? "preview-language-focus-controls.json" : "preview-english-fresh.json"]: JSON.stringify({ build: listing.build, mount, locale: "fr-CA", selected: "en", scope: "fresh chooser and keyboard preview" }) + "\n" });
    console.log("Fresh unrecognized locale selected English and both previews edited/reset:", evidence);
  } else {
  const page = await browser.newPage({ ...(darkPreference ? { colorScheme: "dark" } : {}), locale: "de-DE", viewport: { width: 390, height: 844 }, ...(engine !== "chromium" ? {} : { isMobile: true, hasTouch: true }) });
  if (staged) await page.addInitScript(() => {
    window.previewGpuRequests = 0;
    Object.defineProperty(navigator, "gpu", { configurable: true, value: { requestAdapter: async () => { window.previewGpuRequests++; return null; } } });
  });
  const captureResponses = process.argv.slice(5).includes("--response-evidence");
  const responses = [];
  const requested = [], sizes = [], runtimeErrors = [];
  page.on("request", (request) => requested.push(request.url()));
  page.on("pageerror", (error) => runtimeErrors.push(error.message));
  if (staged) page.on("response", (response) => {
    if (captureResponses) { const row = responseEvidence(new URL(base).origin, { url: response.url(), status: response.status(), kind: response.request().resourceType(), length: response.headers()["content-length"] }); if (row) responses.push(row); }
    if (response.status() >= 400) runtimeErrors.push(`${response.status()} ${response.url()}`);
    const bytes = Number(response.headers()["content-length"]);
    if (response.ok() && Number.isSafeInteger(bytes) && bytes >= 0) sizes.push(bytes);
  });
  const started = performance.now();
  assert.equal((await page.goto(base + mount + "?locale=de")).status(), 200);
  if (staged) {
    await expect(page.locator('head meta[name="semio-trial-identity"]')).toHaveAttribute("content", listing.trialIdentity);
    const status = page.getByText(manifest.labels.de.unavailable, { exact: true });
    await expect(status).toHaveCount(2);
    if (expectLandingLabels) await previewLandingLabels(page, manifest.labels.de);
    await page.evaluate(() => document.fonts.ready.then(() => undefined));
    for (const width of [390, 320, 390]) {
      await page.setViewportSize({ width, height: 844 });
      assert(await status.evaluateAll((elements) => elements.every((element) => {
        const card = element.closest("section").getBoundingClientRect();
        const text = document.createRange();
        text.selectNodeContents(element);
        const bounds = text.getBoundingClientRect();
        return bounds.left >= Math.max(0, card.left) - 1 && bounds.right <= Math.min(innerWidth, card.right) + 1;
      })), `The localized editor status must fit inside both cards at ${width} px.`);
    }
  }
  if (darkPreference) {
    const result = await page.evaluate(() => {
      const title = document.querySelector("h1"), value = document.querySelector('svg text[font-weight="bold"]');
      const node = value?.parentElement?.querySelector("rect");
      return { preference: matchMedia("(prefers-color-scheme: dark)").matches, rootClass: document.documentElement.className, bodyClass: document.body.className, title: title && getComputedStyle(title).color, value: value && getComputedStyle(value).fill, nodeBackground: node && getComputedStyle(node).fill, bodyBackground: getComputedStyle(document.body).backgroundColor, rootBackground: getComputedStyle(document.documentElement).backgroundColor, rootScheme: getComputedStyle(document.documentElement).colorScheme };
    });
    console.log("Dark preference observed:", JSON.stringify(result));
    assert(result.preference);
    assert.equal(result.rootScheme, "dark");
    assert.equal(result.title, "rgb(247, 243, 227)");
    assert.equal(result.value, "rgb(247, 243, 227)");
    assert.equal(result.nodeBackground, "rgb(0, 17, 23)");
    assert.equal(result.bodyBackground, "rgb(0, 17, 23)");
    await publishBrowserProof(staged, { "preview-dark-preference.json": JSON.stringify({ build: listing.build, mount, ...result }) + "\n", "preview-dark-preference.png": await page.screenshot({ fullPage: true }) });
  }
  const width = page.getByRole("slider", { name: "Breite", exact: true });
  const geometryStatuses = expectAnnouncements ? manifest.editors.map((editor) => page.getByRole("region", { name: editor.name.de, exact: true }).locator('[role="status"][aria-live="polite"][aria-atomic="true"]')) : [];
  for (const status of geometryStatuses) await expect(status).toHaveText("");
  await expect(width).toHaveValue("30");
  await expect(width).toHaveAttribute("min", "1");
  await expect(width).toHaveAttribute("max", "100");
  const rectangle = page.getByRole("img", { name: staged ? manifest.editors[0].preview.de : "Drawing preview" }).locator('rect[fill="none"]');
  await expect(rectangle).toHaveAttribute("width", expectDrawingScale ? "67.5" : "180");
  const previewReadyMs = Math.round(performance.now() - started);
  if (staged) await page.context().setOffline(true);
  for (let step = 0; step < 4; step++) await width.press("ArrowRight");
  await expect(width).toHaveValue("34");
  await expect(rectangle).toHaveAttribute("width", expectDrawingScale ? "76.5" : "204");
  if (expectDescriptions) await expect(page.getByRole("img", { name: manifest.editors[0].preview.de })).toHaveAccessibleDescription("Rechteck, Breite 34, Höhe 10.");
  if (expectAnnouncements) await expect(geometryStatuses[0]).toHaveText("Rechteck, Breite 34, Höhe 10.");

  const sides = page.getByRole("slider", { name: "Seitenanzahl", exact: true });
  const height = page.getByRole("slider", { name: "Säulenhöhe", exact: true });
  const polygons = page.getByRole("img", { name: staged ? manifest.editors[1].preview.de : "Column preview" }).locator("polygon");
  await expect(sides).toHaveValue("6");
  await expect.poll(async () => (await polygons.last().getAttribute("points")).split(" ").length).toBe(6);
  const defaultColumnFace = await polygons.last().getAttribute("points");
  await sides.press("ArrowRight");
  await expect(sides).toHaveValue("7");
  await expect.poll(async () => (await polygons.last().getAttribute("points")).split(" ").length).toBe(7);
  const rotation = page.getByRole("slider", { name: "Ansicht drehen", exact: true });
  if (expectGraphLocales) {
    for (const [index, fixture] of graphLocales.cases.entries()) {
      const graph = page.getByRole("img", { name: manifest.editors[index].preview.de, exact: true });
      const labels = await graph.locator("text").evaluateAll(nodes => nodes.map(node => ({ text: node.textContent, fits: node.getBBox().width <= node.parentElement.querySelector("rect").getBBox().width })));
      for (const caption of fixture.de) assert(labels.some(label => label.text === caption && label.fits), caption);
      if (index === 1) assert(labels.some(label => label.text === graphLocales.decimal.de && label.fits));
    }
  }
  if (expectOrbitRelease) {
    const column = page.getByRole("img", { name: manifest.editors[1].preview.de });
    await column.scrollIntoViewIfNeeded();
    const bounds = await column.boundingBox();
    assert(bounds && bounds.width >= 120);
    const x = Math.round(bounds.x + bounds.width / 3), y = Math.round(bounds.y + bounds.height / 2);
    const mouse = await page.context().newCDPSession(page);
    try {
      await mouse.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
      await mouse.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + 10, y, button: "none", buttons: 1 });
      await expect(rotation).toHaveValue("10");
      await mouse.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: x + 20, y, button: "left", buttons: 0, clickCount: 1 });
      await expect(rotation).toHaveValue("20");
    } finally { await mouse.detach(); }
    for (let i = 0; i < 20; i++) await rotation.press("ArrowLeft");
    await expect(rotation).toHaveValue("0");
  }
  const originalFace = await polygons.last().getAttribute("points");
  if (expectContrast) {
    for (const [index, editor] of manifest.editors.entries()) {
      const graph = page.getByRole("img", { name: editor.preview.de, exact: true });
      const valueColors = await graph.locator('text[font-weight="bold"]').evaluateAll((values) => values.map((value) => ({
        fill: getComputedStyle(value).fill, caption: getComputedStyle(value.parentElement.querySelector("text")).fill,
      })));
      assert.equal(valueColors.length, index === 0 ? 1 : 3);
      assert(valueColors.every(({ fill, caption }) => fill === caption), "Small diagram values should use the readable theme foreground.");
    }
  }
  const orbitStatus = expectAnnouncements ? await geometryStatuses[1].textContent() : undefined;
  await expect(rotation).toHaveValue("0");
  await rotation.press("ArrowRight");
  await expect(rotation).toHaveValue("1");
  await expect(polygons.last()).not.toHaveAttribute("points", originalFace);
  if (expectTouchOrbit) {
    const column = page.getByRole("img", { name: manifest.editors[1].preview.de });
    await column.scrollIntoViewIfNeeded();
    const bounds = await column.boundingBox();
    assert(bounds && bounds.width >= 120 && bounds.height > 0);
    const x = Math.round(bounds.x + bounds.width / 3), y = Math.round(bounds.y + bounds.height / 2);
    const beforeTouch = await polygons.last().getAttribute("points");
    const touch = await page.context().newCDPSession(page);
    try {
      await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + 17, y }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + 35, y }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await expect(rotation).toHaveValue("36");
      await expect(polygons.last()).not.toHaveAttribute("points", beforeTouch);
    } finally {
      await touch.detach();
    }
  }
  if (expectVerticalPan) {
    assert(staged && listing, "Vertical pan proof requires a staged preview.");
    const column = page.getByRole("img", { name: manifest.editors[1].preview.de });
    await column.scrollIntoViewIfNeeded();
    const scroller = column.locator("xpath=ancestor::main[1]");
    await scroller.evaluate(element => { element.scrollTop = Math.max(0, element.scrollTop - 80); });
    const before = await scroller.evaluate(element => ({ top: element.scrollTop, max: element.scrollHeight - element.clientHeight, overflow: getComputedStyle(element).overflowY }));
    assert(["auto", "scroll"].includes(before.overflow) && before.max > before.top + 10, "The actual preview ancestor must have room to scroll down.");
    const bounds = await column.boundingBox();
    assert(bounds, "The column image must have bounds.");
    const gesture = verticalPanGesture(bounds, page.viewportSize());
    assert(gesture, "The image must be sufficiently visible for a vertical pan.");
    const oldRotation = await rotation.inputValue(), touch = await page.context().newCDPSession(page);
    try {
      await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ id: 1, x: gesture.x, y: gesture.startY }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ id: 1, x: gesture.x, y: gesture.endY }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await expect.poll(() => scroller.evaluate(element => element.scrollTop)).toBeGreaterThan(before.top);
      await expect(rotation).toHaveValue(oldRotation);
      const after = await scroller.evaluate(element => element.scrollTop);
      await publishBrowserProof(staged, { "preview-vertical-pan.json": JSON.stringify({ build: listing.build, mount, before, after, rotation: oldRotation, gesture }) + "\n", "preview-vertical-pan.png": await page.screenshot() });
    } finally { await touch.detach(); }
  }
  if (expectPinchZoom) {
    assert(staged && listing, "Pinch proof requires a staged preview.");
    const column = page.getByRole("img", { name: manifest.editors[1].preview.de });
    await column.scrollIntoViewIfNeeded();
    const bounds = await column.boundingBox();
    assert(bounds && bounds.width >= 160 && bounds.height >= 80);
    const x = Math.round(bounds.x + bounds.width / 2), y = Math.round(bounds.y + bounds.height / 2);
    const touch = await page.context().newCDPSession(page);
    try {
      const before = await page.evaluate(() => visualViewport.scale);
      await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ id: 1, x: x - 20, y }, { id: 2, x: x + 20, y }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ id: 1, x: x - 70, y }, { id: 2, x: x + 70, y }] });
      await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await expect.poll(() => page.evaluate(() => visualViewport.scale)).toBeGreaterThan(before);
      const after = await page.evaluate(() => visualViewport.scale);
      await publishBrowserProof(staged, { "preview-pinch-zoom.json": JSON.stringify({ build: listing.build, mount, before, after }) + "\n", "preview-pinch-zoom.png": await page.screenshot() });
      await touch.send("Emulation.setPageScaleFactor", { pageScaleFactor: 1 });
    } finally { await touch.detach(); }
  }
  let images;
  if (expectAnnouncements) await expect(geometryStatuses[1]).toHaveText(orbitStatus);
  const tilt = expectTilt ? page.getByRole("slider", { name: "Ansicht neigen", exact: true }) : undefined;
  if (tilt) {
    await expect(tilt).toHaveValue("0");
    await expect(tilt).toHaveAttribute("min", "-20");
    await expect(tilt).toHaveAttribute("max", "45");
    const untilted = await polygons.last().getAttribute("points");
    await tilt.press("End");
    await expect(tilt).toHaveValue("45");
    await expect(polygons.last()).not.toHaveAttribute("points", untilted);
    if (expectAnnouncements) await expect(geometryStatuses[1]).toHaveText(orbitStatus);
  }
  if (staged) {
    images = {};
    for (const [index, editor] of manifest.editors.entries()) {
      images[`preview-${index + 2}d-${darkPreference ? "dark-preference" : expectVerticalPan ? "vertical-pan" : expectPinchZoom ? "pinch" : expectOrbitRelease ? "orbit-release" : engine === "chromium" ? "mobile" : engine + "-narrow"}.png`] = await page.getByRole("region", { name: editor.name.de, exact: true }).screenshot();
    }
  }
  await height.press("Home");
  await expect(height).toHaveValue("0");
  await expect(polygons).toHaveCount(1);
  if (expectDescriptions) await expect(page.getByRole("img", { name: manifest.editors[1].preview.de })).toHaveAccessibleDescription("Profil mit 7 Seiten und Radius 0,5.");
  if (expectAnnouncements) await expect(geometryStatuses[1]).toHaveText("Profil mit 7 Seiten und Radius 0,5.");
  if (expectDrawingScale) {
    await width.press("End");
    await expect(width).toHaveValue("100");
    await expect(rectangle).toHaveAttribute("width", "225");
    await width.press("ArrowLeft");
    await expect(width).toHaveValue("99");
    await expect(rectangle).toHaveAttribute("width", "222.75");
    await width.press("Home");
    await expect(width).toHaveValue("1");
    await expect(rectangle).toHaveAttribute("width", "2.25");
    await expect(rectangle).toHaveAttribute("height", "22.5");
    await expect(rectangle).toHaveAttribute("stroke-width", "2.25");
  }
  if (expectReset) {
    const drawingReset = page.getByRole("region", { name: manifest.editors[0].name.de, exact: true }).getByRole("button", { name: "Vorschau zurücksetzen" });
    const columnReset = page.getByRole("region", { name: manifest.editors[1].name.de, exact: true }).getByRole("button", { name: "Vorschau zurücksetzen" });
    await drawingReset.press("Enter");
    await expect(drawingReset).toBeFocused();
    await expect(width).toHaveValue("30");
    await expect(rectangle).toHaveAttribute("width", expectDrawingScale ? "67.5" : "180");
    await expect(sides).toHaveValue("7");
    if (expectAnnouncements) await expect(geometryStatuses[0]).toHaveText("Rechteck, Breite 30, Höhe 10.");
    await columnReset.press("Space");
    await expect(columnReset).toBeFocused();
    await expect(sides).toHaveValue("6");
    await expect(height).toHaveValue("6");
    await expect(rotation).toHaveValue("0");
    if (tilt) await expect(tilt).toHaveValue("0");
    await expect(polygons.last()).toHaveAttribute("points", defaultColumnFace);
  }
  if (staged) {
    assert.equal(await page.evaluate(() => window.previewGpuRequests), 0, "A preview-only build must not ask for a GPU adapter.");
    assert(!requested.some((url) => decodeURI(new URL(url).pathname).endsWith("🔣️site.json")), "An empty compiled trial does not need its listing to show the previews.");
    assert(!requested.some((url) => new URL(url).pathname.split("/").includes("renderer-modules")), "An empty compiled trial must not fetch renderer runtime assets.");
    await page.evaluate(() => { location.hash = "/generation2d"; });
    await expect(page.getByText(manifest.labels.de.unavailable, { exact: true })).toHaveCount(1);
    await expect(page.getByRole("slider")).toHaveCount(0);
  }
  assert.deepEqual(runtimeErrors, []);
  assert(!requested.some((url) => /\.wasm(?:\.gz\.bin)?$/u.test(new URL(url).pathname)), "Previews must not load a Wasm engine.");
  if (staged && images) {
    assert.deepEqual(JSON.parse(await readFile(join(staged, "🔣️site.json"), "utf8")), listing, "The preview manifest stayed fixed during browser proof.");
    const metrics = JSON.stringify({ mount, previewReadyMs, elapsedMs: Math.round(performance.now() - started), requests: requested.length, declaredResponseBytes: sizes.reduce((sum, bytes) => sum + bytes, 0) });
    if (captureResponses) {
      assert.equal(declaredTotal(responses), sizes.reduce((sum, bytes) => sum + bytes, 0), "Same-origin evidence must match the existing declared response total.");
      const entries = await page.evaluate(() => performance.getEntriesByType("resource").concat(performance.getEntriesByType("navigation")).map(entry => ({ name: entry.name, initiatorType: entry.initiatorType, startTime: entry.startTime, responseEnd: entry.responseEnd, transferSize: entry.transferSize, encodedBodySize: entry.encodedBodySize, decodedBodySize: entry.decodedBodySize })));
      const timings = entries.map(entry => resourceTimingEvidence(new URL(base).origin, entry)).filter(Boolean);
      images["preview-response-evidence.json"] = JSON.stringify({ build: listing.build, mount, responses, timings }) + "\n";
    }
    const evidence = await publishBrowserProof(staged, { ...images, [darkPreference ? "preview-dark-landing-metrics.json" : expectVerticalPan ? "preview-vertical-pan-metrics.json" : expectPinchZoom ? "preview-pinch-landing-metrics.json" : expectOrbitRelease ? "preview-orbit-release-metrics.json" : engine === "chromium" ? "preview-landing-metrics.json" : `preview-${engine}-landing-metrics.json`]: metrics + "\n" });
    console.log(evidence, metrics);
  }
  console.log(`Mounted path ${mount}. The shipped previews responded to keyboard controls in ${engine === "chromium" ? "Chromium" : engine + " (narrow desktop emulation)"} at 390 px, with localized labels and no Wasm requests${staged ? ", after disconnecting the loaded page" : ""}.`);
  }
} finally {
  await browser?.close();
  await closeServer?.();
  await rm(root, { recursive: true, force: true });
}
