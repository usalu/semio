/** 🧭️ Draws, edits, undoes and exports through the served Draw editor, one isolated page per user journey. */
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { setTimeout as delay } from "node:timers/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, webkit } from "playwright";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import { parseReleaseManifestV1, pinnedNavigationV1, validateReleasePinV1 } from "./🔒️release-pin.mjs";
import { canvasPixelsV1 } from "./📷️canvas-picture.mjs";
import { cropJourneyV1 } from "./✂️crop-journey.mjs";
import { canvasRetirementJourneyV1 } from "./🪟️canvas-retirement.mjs";
import { settleDrawSaveV1, tabHandoverJourneyV1 } from "./🤝️tab-handover.mjs";
import { coalescedPenJourneyV1 } from "./🖊️coalesced-pen.mjs";
import { pressureJourneyV1 } from "./🖌️pressure-journey.mjs";
import { touchPinchJourneyV1 } from "./🫳️touch-journey.mjs";
import touchFixture from "./🫳️touch-plan.json" with { type: "json" };
import { openCommandForm, openCommandRow } from "./🎛️commands.mjs";
import { renderedColourBoundsV1, renderedColourTargetV1, worldPointFromColourBoundsV1 } from "./🎯️pixel-target.mjs";
import { assertKeyboardShapeBoundsV1, assertKeyboardShapePixelsV1, keyboardShapeBoundsV1, keyboardShapeFixtureV1 } from "./🎹️shape-modifiers.mjs";
import { clipboardSourceJourneyV1, denyClipboardAccessProbeV1 } from "./📋️clipboard-source.mjs";
import { gradientInteriorV1, gradientStrokeBandV1, gradientPreviewChangedV1, gradientPreviewMatchesV1 } from "./🌈️gradient-preview.mjs";
import { assertPatternPreviewV1, patternInteriorV1 } from "./🧱️pattern-preview.mjs";
import { assertDrawRasterOrientationV1 } from "./📥️raster-orientation.mjs";
import { assertDrawSvgImportRasterV1 } from "./📥️svg-roundtrip.mjs";
import patternFixture from "./🧱️pattern-preview.json" with { type: "json" };
import gradientFixture from "./🌈️gradient-preview.json" with { type: "json" };
import stopNames from "../../🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/stop-accessible-names.json" with { type: "json" };

const root = dirname(fileURLToPath(import.meta.url));
const read = name => JSON.parse(readFileSync(join(root, name), "utf8"));
const shared = read("🔣️.json"), fixture = read("🧭️journeys.json");
const args = process.argv.slice(2);
const flag = name => { const index = args.indexOf(name); assert(index >= 0 && args[index + 1] && !args[index + 1].startsWith("--"), `${name} required`); return args[index + 1]; };
const url = new URL(flag("--serve")), locale = flag("--locale"), output = resolve(flag("--output"));
const only = args.includes("--journey") ? flag("--journey") : undefined;
const browserEngine = args.includes("--browser") ? flag("--browser") : "chromium";
assert(browserEngine === "chromium" || browserEngine === "webkit" && ["rasterOrientation", "cropRasterPicker"].includes(only), "WebKit is supported for rasterOrientation and cropRasterPicker");
const releaseVersion = args.includes("--release-version") ? flag("--release-version") : undefined;
const manifestSha256 = args.includes("--manifest-sha256") ? flag("--manifest-sha256") : undefined;
assert(manifestSha256 === undefined || releaseVersion && /^[a-f0-9]{64}$/u.test(manifestSha256), "--manifest-sha256 needs a lowercase SHA-256 and --release-version");
assert(releaseVersion === undefined || /^[a-f0-9]{64}$/u.test(releaseVersion), "Draw acceptance needs a SHA-256 release version pin");
const blankStart = args.includes("--blank-start");
const gpuBackend = process.env.SEMIO_PAGES_GPU ?? "software";
assert(fixture.locales.includes(locale), "Explicit supported locale required");
assert(["native", "software"].includes(gpuBackend), "Supported GPU backend required");
url.searchParams.set("plugin", "draw");
if (["keyboardShapeModifiers", "clipboardSource", "gradientHandles", "patternPreview", "brushPressure", "canvasRetirement", "importAndExport", "rasterOrientation", "cropRaster", "cropRasterPicker"].includes(only)) url.searchParams.set("lang", locale);
mkdirSync(output, { recursive: true });
const labels = fixture.labels[locale];
const mod = process.platform === "darwin" ? "Meta" : "Control";
const report = { url: url.href, locale, blankStart, gpuBackend, journeys: [] };
const save = () => writeFileSync(join(output, "journeys-report.json"), JSON.stringify(report, null, 2));
const manifestUrl = new URL("semio-release.json", url).href;
let releasePin;


const waitForDrawReady = async page => {
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
  assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), shared.ready);
};

const navigateDrawRelease = (page, navigation) => releasePin
  ? pinnedNavigationV1(page, manifestUrl, releasePin, validateReleasePinV1, navigation)
  : navigation();

const open = async (page, errors, journey) => {
  const keyboardInputOnly = journey === "keyboardShapeModifiers";
  const clipboardSource = journey === "clipboardSource";
  if (clipboardSource) await page.addInitScript(denyClipboardAccessProbeV1);
  if (keyboardInputOnly) await page.addInitScript(() => {
    window.__drawKeyboardShapePointers = 0;
    window.addEventListener("pointerdown", event => {
      if (event.target instanceof Element && event.target.closest('[data-drawing-surface], [data-ui-node-key="drawing.play.composite"] canvas')) window.__drawKeyboardShapePointers++;
    }, true);
  });
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  page.on("pageerror", error => errors.push(String(error)));
  page.on("console", message => { if (message.type() === "error" || message.type() === "warning" && message.text().includes("refused: dispatch-failed")) errors.push(message.text()); });
  const navigation = () => page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
  await navigateDrawRelease(page, navigation);
  await waitForDrawReady(page);
  const surface = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const canvas = surface.locator("canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  if (!blankStart) {
    await page.locator('[id="playground.navbar.fixture"]').first().click({ timeout: 60000 });
    await page.getByRole("option", { name: shared.blankExample.labels[locale], exact: true }).click({ timeout: 15000 });
  }
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
  const counts = async (layers, selected) => {
    if (!await status.isVisible()) {
      if (keyboardInputOnly) await engagement.press("Enter", { timeout: 15000 });
      else await engagement.click({ timeout: 15000 });
    }
    await page.waitForFunction(({ layers, selected }) => {
      const match = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/);
      return match && Number(match[1]) === layers && (selected === undefined || Number(match[2]) === selected);
    }, { layers, selected }, { timeout: 30000 });
  };
  const at = async ([x, y]) => { const box = await canvas.boundingBox(); assert(box, "Visible canvas required"); return [box.x + box.width * x, box.y + box.height * y]; };
  const click = async (point, options) => page.mouse.click(...await at(point), options);
  const drag = async (from, to, offset = [0, 0], whileHeld) => {
    const start = await at(from), end = await at(to);
    await page.mouse.move(...start);
    await page.mouse.down();
    try {
      await page.mouse.move(end[0] + offset[0], end[1] + offset[1], { steps: 12 });
      return await whileHeld?.();
    } finally {
      await page.mouse.up();
    }
  };
  const key = async value => {
    await page.waitForFunction(() => {
      const drawing = document.querySelector('[data-surface-role="editor"] [data-drawing-surface]');
      if (!drawing || drawing.closest("[inert]")) return false;
      drawing.focus({ preventScroll: true });
      return document.activeElement === drawing;
    }, undefined, { timeout: 15000 });
    await page.keyboard.press(value);
  };
  const keyboardReady = utility => page.waitForFunction(value => {
    const surface = document.querySelector('[data-surface-role="editor"] [data-drawing-surface]');
    return surface?.getAttribute("data-canvas-keyboard-utility") === value;
  }, utility, { timeout: 15000 });
  const picture = async (condition = () => true) => {
    await key(`${mod}+Shift+a`);
    await page.waitForFunction(() => /· 0 (?:selected|ausgewählt)/.test(document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? ""), undefined, { timeout: 30000 });
    await page.mouse.move(2, 2);
    let previous = await canvasPixelsV1(canvas);
    for (let attempt = 0; attempt < 40; attempt++) {
      await delay(150);
      const next = await canvasPixelsV1(canvas);
      if (next.equals(previous) && condition(next)) return next;
      previous = next;
    }
    throw Error("The canvas never settled");
  };
  const reversible = async (name, act) => {
    const before = await picture();
    await act(before);
    const after = await picture(next => !next.equals(before));
    assert(!after.equals(before), `${name}: nothing changed on the canvas`);
    await key(`${mod}+z`);
    assert((await picture(next => next.equals(before))).equals(before), `${name}: one undo must restore the picture`);
    await key(`${mod}+Shift+z`);
    assert((await picture(next => next.equals(after))).equals(after), `${name}: redo must restore the picture`);
    return after;
  };
  const layersPanel = async () => {
    const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.artifact"]').first();
    if (!await panel.isVisible()) await page.locator('button[id="framework.panel.artifact"]').first().click({ timeout: 15000 });
    return panel.locator('[role="treeitem"][data-tree-row-kind="leaf"][data-drag-mime="application/x-semio-tree-row-reorder"]');
  };
  const inspector = async () => {
    const panel = page.locator('[data-slot="panel"][id="framework.panelTab.framework.panel.inspection"]').first();
    if (!await panel.isVisible()) await page.locator('button[id="framework.panel.inspection"]').first().click({ timeout: 15000 });
    return panel;
  };
  const recolour = async () => {
    const panel = await inspector();
    const field = panel.locator('[data-ui-node-key="drawing-inspector.fillColor"] input[id$="drawing-inspector.fillColor.input-hex"]').first();
    await field.fill(fixture.colour);
    await field.blur();
  };
  const rectangle = async ([from, to], layers) => { await key("r"); await drag(from, to); await counts(layers, 1); };
  const downloadDrawing = async format => {
    const form = await openCommandForm(page, shared.exportCommand);
    await form.arg("format").click({ timeout: 15000 });
    await page.getByRole("option", { name: format, exact: true }).click({ timeout: 15000 });
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), form.execute.click({ timeout: 15000 })]);
    assert.equal(await download.failure(), null);
    return download;
  };
  const exportPngFrame = async name => {
    const download = await downloadDrawing(labels.format);
    const path = join(output, name);
    await download.saveAs(path);
    const image = await loadImage(readFileSync(path));
    const target = createCanvas(image.width, image.height).getContext("2d");
    target.drawImage(image, 0, 0);
    return { width: image.width, height: image.height, rgba: target.getImageData(0, 0, image.width, image.height).data };
  };
  const exportPng = async name => (await exportPngFrame(name)).rgba;
  const exportText = async format => readFileSync(await (await downloadDrawing(format)).path(), "utf8");
  const saved = () => exportText(labels.documentFormat);
  const exportSvg = () => exportText("SVG");
  const changes = async (name, act) => {
    const document = await saved();
    await reversible(name, act);
    const edited = await saved();
    assert.notEqual(edited, document, `${name}: the saved document must change`);
    return edited;
  };
  const field = async (id, value) => {
    const input = (await inspector()).locator(`input[id$="drawing-inspector.${id}"]`).first();
    await input.fill(value);
    await input.blur();
  };
  const row = async id => (await inspector()).locator(`:is([id="drawing-inspector.${id}"], [id="panel:framework.panel.inspection/drawing-inspector.${id}"])`).first().click({ timeout: 15000 });
  const centre = ([[x0, y0], [x1, y1]]) => [(x0 + x1) / 2, (y0 + y1) / 2];
  const selectAll = async () => key(`${mod}+a`);
  await counts(0, 0);
  return { saved, changes, field, row, centre, selectAll, page, canvas, counts, at, click, drag, key, keyboardReady, picture, reversible, layersPanel, inspector, recolour, rectangle, exportPng, exportPngFrame, exportSvg };
};

const journeys = {
  async rectangleRecolour(draw) {
    await draw.reversible("rectangle", () => draw.rectangle(fixture.shapes.first, 1));
    await draw.reversible("recolour", async () => { await draw.key("v"); await draw.click(draw.centre(fixture.shapes.first)); await draw.counts(1, 1); await draw.recolour(); });
  },
  async penPath(draw) {
    const { anchors, pull, nodeDrag } = fixture.pen;
    await draw.reversible("pen", async () => {
      await draw.key("p");
      await draw.click(anchors[0]);
      await draw.drag(anchors[1], [anchors[1][0] + pull[0], anchors[1][1] + pull[1]]);
      await draw.click(anchors[2]);
      await draw.click(anchors[0]);
      await draw.counts(1);
    });
    await (await draw.layersPanel()).first().click();
    await draw.reversible("node", async () => {
      await (await draw.layersPanel()).first().click();
      await draw.key("n");
      await draw.drag(anchors[2], [anchors[2][0] + nodeDrag[0], anchors[2][1] + nodeDrag[1]]);
    });
  },
  async pencilStroke(draw) {
    const [first, ...rest] = fixture.pencil;
    await draw.reversible("pencil", async () => {
      await draw.key("b");
      await draw.page.mouse.move(...await draw.at(first));
      await draw.page.mouse.down();
      for (const point of rest) await draw.page.mouse.move(...await draw.at(point), { steps: 6 });
      await draw.page.mouse.up();
      await draw.counts(1);
    });
  },
  async refitStroke(draw) {
    const { anchor, points, viewport, minimumRefitPixels, postRefitPoint, endpointTolerancePixels, replayTolerance } = fixture.refitStroke;
    const translate = (layer, [x, y]) => {
      const t = layer.transform;
      assert.deepEqual([t.scaleX, t.scaleY, t.rotation, t.shear], [1, 1, 0, 0], "The reference and stroke use translation-only transforms");
      return [t.x + x, t.y + y];
    };
    await draw.rectangle(anchor, 1);
    await draw.recolour();
    const baseline = await draw.saved();
    const [reference] = JSON.parse(baseline).layers;
    assert.equal(reference.kind, "shape");
    const { x, y, width, height } = reference.rect;
    const world = [translate(reference, [x, y]), translate(reference, [x + width, y + height])];
    const originalViewport = draw.page.viewportSize();
    assert(originalViewport);
    const measure = async (pixels = undefined) => {
      const painted = await renderedColourBoundsV1(pixels ?? await canvasPixelsV1(draw.canvas), fixture.colour);
      const frame = await draw.canvas.evaluate(canvas => {
        const { x, y, width, height } = canvas.getBoundingClientRect();
        return { x, y, width, height, pixelWidth: canvas.width, pixelHeight: canvas.height };
      });
      return { painted, frame, world };
    };
    const paintedWidth = ({ painted }) => painted.right - painted.left + 1;
    const expectation = (calibration, point) => {
      const { painted, frame } = calibration;
      assert(painted.left > 1 && painted.top > 1 && painted.right < frame.pixelWidth - 2 && painted.bottom < frame.pixelHeight - 2, "The reference rectangle must be fully visible");
      const tolerance = endpointTolerancePixels * Math.max(width / paintedWidth(calibration), height / (painted.bottom - painted.top + 1));
      return { point: worldPointFromColourBoundsV1(calibration, point), tolerance };
    };
    const geometry = async () => {
      const paths = JSON.parse(await draw.saved()).layers.filter(layer => layer.kind === "path");
      assert.equal(paths.length, 1, "The interrupted stroke produces one path");
      const [path] = paths;
      const anchors = path.segments.filter(segment => Array.isArray(segment.to));
      assert.equal(anchors[0]?.kind, "move");
      assert(anchors.length >= 2 && anchors.every(({ to }) => to.length === 2 && to.every(Number.isFinite)));
      return [translate(path, anchors[0].to), translate(path, anchors.at(-1).to)];
    };
    const undoStroke = async () => {
      await draw.key(`${mod}+z`);
      await draw.counts(1);
      assert.equal(await draw.saved(), baseline, "One undo removes the interrupted stroke");
    };
    const refit = async before => {
      await draw.page.setViewportSize(viewport);
      for (let attempt = 0; attempt < 30; attempt++) {
        const after = await measure().catch(error => {
          if (error.message !== "No rendered fixture colour is visible") throw error;
          return null;
        });
        if (after && Math.abs(paintedWidth(after) - paintedWidth(before)) >= minimumRefitPixels) return after;
        await delay(100);
      }
      assert.fail("The painted reference must confirm a camera refit while the stroke is held");
    };
    const hold = async ({ resize = false, continueAfterRefit = false } = {}) => {
      await draw.page.setViewportSize(originalViewport);
      await draw.key("Shift+1");
      const before = await measure(await draw.picture());
      await draw.key("b");
      await draw.keyboardReady("pencil");
      const positions = await Promise.all(points.map(draw.at));
      let last = expectation(before, positions.at(-1)), after;
      const first = expectation(before, positions[0]);
      await draw.page.mouse.move(...positions[0]);
      await draw.page.mouse.down();
      try {
        for (const point of positions.slice(1)) await draw.page.mouse.move(...point, { steps: 3 });
        if (resize) {
          await draw.page.evaluate(() => {
            const controller = new AbortController();
            const guard = { interrupted: false, controller };
            window.drawRefitGuard = guard;
            const mark = () => { guard.interrupted = true; };
            for (const type of ["blur", "pointercancel", "lostpointercapture"]) window.addEventListener(type, mark, { signal: controller.signal, capture: true });
          });
          after = await refit(before);
          if (continueAfterRefit) {
            const position = await draw.at(postRefitPoint);
            last = expectation(after, position);
            await draw.page.mouse.move(...position, { steps: 3 });
          }
          assert.equal(await draw.page.evaluate(() => {
            const guard = window.drawRefitGuard;
            guard.controller.abort();
            return guard.interrupted;
          }), false, "The browser kept the pointer until the explicit interruption");
        }
        await draw.page.evaluate(() => window.dispatchEvent(new Event("blur")));
      } finally {
        await draw.page.mouse.up();
      }
      await draw.counts(2);
      const ends = await geometry();
      for (const [index, { point: [x, y], tolerance }] of [first, last].entries()) {
        const [actualX, actualY] = ends[index];
        assert(Math.hypot(actualX - x, actualY - y) <= tolerance, `Stroke endpoint ${index + 1} differs from the calibrated world point`);
      }
      return { fittedWidth: paintedWidth(before), refittedWidth: after && paintedWidth(after), ends };
    };

    const control = await hold();
    await undoStroke();
    const retained = await hold({ resize: true });
    assert(Math.abs(retained.fittedWidth - control.fittedWidth) <= 2, "Both strokes begin with the same fitted camera");
    for (const [index, [x, y]] of control.ends.entries()) {
      const [actualX, actualY] = retained.ends[index];
      assert(Math.hypot(actualX - x, actualY - y) <= replayTolerance, `The pre-refit endpoint ${index + 1} did not survive interruption`);
    }
    await undoStroke();
    const extended = await hold({ resize: true, continueAfterRefit: true });
    await undoStroke();
    await draw.key(`${mod}+Shift+z`);
    await draw.counts(2);
    assert.deepEqual(await geometry(), extended.ends, "Redo preserves the path endpoints");
    return { control, retained, extended };
  },
  async snappingDrag(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.shapes.second, 2);
    const [[x0, y0], [x1, y1]] = fixture.shapes.second;
    const centre = [(x0 + x1) / 2, (y0 + y1) / 2], to = [centre[0], centre[1] + fixture.snap.exact];
    await draw.key("a");
    await draw.reversible("move", () => draw.drag(centre, to));
    const exact = await draw.picture();
    await draw.key(`${mod}+z`);
    await draw.key("a");
    await draw.drag(centre, to, [fixture.snap.nearPixels, 0]);
    assert((await draw.picture()).equals(exact), "A move released near an alignment must land on it");
  },
  async patternPreview(draw) {
    const { width, height, drop, shape, left, right } = patternFixture;
    const panel = await draw.inspector();
    await panel.waitFor({ state: "visible", timeout: 30000 });
    await draw.key(`${mod}+0`);
    const source = createCanvas(width, height), paint = source.getContext("2d");
    [left, right].forEach((colour, part) => {
      paint.fillStyle = `rgb(${colour.slice(0, 3).join(",")})`;
      paint.fillRect(part * width / 2, 0, width / 2, height);
    });
    await draw.canvas.evaluate((canvas, { encoded, drop }) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(encoded), char => char.charCodeAt(0))], "pattern-preview.png", { type: "image/png" }));
      const bounds = canvas.getBoundingClientRect();
      const clientX = bounds.left + drop[0] * bounds.width, clientY = bounds.top + drop[1] * bounds.height;
      for (const type of ["dragover", "drop"]) canvas.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer, clientX, clientY }));
    }, { encoded: source.toBuffer("image/png").toString("base64"), drop });
    await draw.counts(1);
    await draw.rectangle(shape, 2);
    const section = panel.locator('[id$="drawing-inspector.fill.pattern"][data-tree-row-kind="section"]').first();
    await section.waitFor({ state: "visible", timeout: 30000 });
    if (await section.getAttribute("data-state") === "closed") await section.click({ timeout: 15000 });
    const readPatternPreview = async slot => {
      const previewKey = `drawing-inspector.${slot}.pattern.0.preview`;
      const preview = panel.locator(`img[data-ui-node-key="${previewKey}"][src]:not([src=""])`).first();
      await preview.waitFor({ state: "visible", timeout: 30000 });
      const bytes = await preview.evaluate(async image => {
        await image.decode();
        return Array.from(new Uint8Array(await (await fetch(image.currentSrc)).arrayBuffer()));
      });
      return Uint8Array.from(bytes);
    };
    const originalPreview = await readPatternPreview("fill");
    const dimensions = await assertPatternPreviewV1(originalPreview);
    const colour = "#" + left.slice(0, 3).map(channel => channel.toString(16).padStart(2, "0")).join("");
    for (let attempt = 0; ; attempt++) {
      try { await renderedColourBoundsV1(await canvasPixelsV1(draw.canvas), colour); break; }
      catch (error) { if (attempt === 39) throw error; await delay(150); }
    }
    const colours = async () => patternInteriorV1(await canvasPixelsV1(draw.canvas));
    const expectInterior = async expected => {
      for (let attempt = 0; attempt < 40; attempt++) {
        const rendered = await colours();
        if (rendered.every(found => found === expected)) return;
        await delay(150);
      }
      assert.deepEqual(await colours(), [expected, expected], "The selected rectangle must show both pattern colours only while the fill is applied");
    };
    await expectInterior(false);
    const apply = panel.getByRole("treeitem", { name: labels.applyPattern, exact: true }).first();
    await apply.press("Enter", { timeout: 15000 });
    const attributes = async () => {
      const document = JSON.parse(await draw.saved());
      const rectangle = document.layers.find(layer => layer.kind === "shape");
      assert(rectangle, "The fixture rectangle must be present in the exported drawing");
      return rectangle.attributes;
    };
    const fill = async () => (await attributes()).fill;
    const applied = await fill();
    assert.equal(applied.kind, "pattern");
    assert.equal(typeof applied.asset, "string");
    assert.deepEqual([applied.width, applied.height], [width, height]);
    await expectInterior(true);
    await draw.key(`${mod}+z`);
    assert.notEqual((await fill())?.kind, "pattern");
    await expectInterior(false);
    await draw.key(`${mod}+Shift+z`);
    assert.deepEqual(await fill(), applied);
    await expectInterior(true);
    const expectSvgTile = async () => {
      const tile = await draw.page.evaluate(svg => {
        const document = new DOMParser().parseFromString(svg, "image/svg+xml");
        const pattern = document.querySelector("pattern");
        if (!pattern) return null;
        const image = pattern.querySelector("image");
        return {
          units: pattern.getAttribute("patternUnits"),
          extent: ["width", "height"].map(axis => Number(pattern.getAttribute(axis))),
          href: image?.getAttribute("href") ?? image?.getAttributeNS("http://www.w3.org/1999/xlink", "href"),
          used: [...document.querySelectorAll("[fill], [stroke]")].some(element => ["fill", "stroke"].some(attribute => element.getAttribute(attribute) === `url(#${pattern.id})`)),
        };
      }, await draw.exportSvg());
      assert(tile, "The SVG must declare the shape's image pattern");
      assert.equal(tile.units, "userSpaceOnUse");
      assert.deepEqual(tile.extent, [width, height]);
      assert(tile.used, "The exported shape must reference the image pattern");
      assert.match(tile.href ?? "", /^data:image\/png;base64,/u);
      await assertPatternPreviewV1(Buffer.from(tile.href.split(",")[1], "base64"), width);
    };
    await expectSvgTile();
    const strokeType = panel.locator('[data-ui-node-key="drawing-inspector.stroke.paint.type"][role="combobox"]').first();
    if (!(await attributes()).stroke) {
      await panel.locator('[id$="drawing-inspector.strokeEnabled.input"]').first().click({ timeout: 15000 });
    }
    await draw.field("strokeWidth.input", String(gradientFixture.strokeBand.strokeWidth));
    await strokeType.click({ timeout: 30000 });
    await draw.page.getByRole("option", { name: labels.linearGradient, exact: true }).click({ timeout: 15000 });
    const stopPosition = stopNames.cases.find(row => row.locale === locale && row.slot === "stroke")?.names[0][2];
    assert(stopPosition, "The fixture must name the first stroke gradient stop position");
    await panel.getByRole("spinbutton", { name: stopPosition, exact: true }).waitFor({ state: "visible", timeout: 30000 });
    const initialGradient = (await attributes()).stroke;
    assert.equal(initialGradient.width, gradientFixture.strokeBand.strokeWidth);
    assert.equal(initialGradient.paint.kind, "linearGradient");
    assert.equal(initialGradient.paint.stops.length, 2);
    const gradientTarget = panel.locator('[data-ui-node-key="drawing-inspector.gradient-target.input"][role="combobox"]').first();
    await gradientTarget.click({ timeout: 30000 });
    await draw.page.getByRole("option", { name: labels.stroke, exact: true }).click({ timeout: 15000 });
    await draw.key("v");
    await draw.keyboardReady("selectDirect");
    const [[x0, y0], [x1, y1]] = shape;
    const cssHeight = await draw.canvas.evaluate(canvas => canvas.getBoundingClientRect().height);
    const strokeBand = () => canvasPixelsV1(draw.canvas).then(png => gradientStrokeBandV1(png, shape, cssHeight));
    const stableBand = async (condition, message) => {
      let previous;
      for (let attempt = 0; attempt < 40; attempt++) {
        const sample = await strokeBand();
        if (previous && gradientPreviewMatchesV1(previous, sample) && condition(sample)) return sample;
        previous = sample;
        await delay(150);
      }
      throw Error(message);
    };
    const initialPixels = await stableBand(() => true, "The original stroke did not settle");
    const heldPixels = await draw.drag([x0, (y0 + y1) / 2], [x0 + (x1 - x0) * gradientFixture.strokeBand.dragAcross, y0], [0, 0],
      () => stableBand(pixels => gradientPreviewChangedV1(initialPixels, pixels), "The canvas stroke did not repaint while dragging"));
    const movedGradient = await attributes();
    assert.deepEqual(movedGradient.fill, applied, "Dragging a stroke gradient must leave the fill intact");
    assert.equal(movedGradient.stroke.paint.kind, "linearGradient");
    assert.notEqual(movedGradient.stroke.paint.y1, initialGradient.paint.y1, "The canvas stroke handle must move the start of the gradient");
    await stableBand(pixels => gradientPreviewMatchesV1(heldPixels, pixels), "The committed stroke does not match the held preview");
    await draw.key(`${mod}+z`);
    assert.deepEqual((await attributes()).stroke, initialGradient);
    await stableBand(pixels => gradientPreviewMatchesV1(initialPixels, pixels), "Undo did not restore the original stroke on the canvas");
    await draw.key(`${mod}+Shift+z`);
    const gradient = (await attributes()).stroke;
    assert.deepEqual(gradient, movedGradient.stroke);
    await stableBand(pixels => gradientPreviewMatchesV1(heldPixels, pixels), "Redo did not reproduce the held stroke preview on the canvas");
    const strokeSection = panel.locator('[id$="drawing-inspector.stroke.pattern"][data-tree-row-kind="section"]').first();
    await strokeSection.waitFor({ state: "visible", timeout: 30000 });
    if (await strokeSection.getAttribute("data-state") === "closed") await strokeSection.click({ timeout: 15000 });
    const strokeApply = panel.getByRole("treeitem", { name: labels.applyStrokePattern, exact: true }).first();
    await strokeApply.press("Enter", { timeout: 15000 });
    const patterned = await attributes();
    const { paint: strokePaint, ...strokeGeometry } = patterned.stroke;
    const { paint: gradientPaint, ...gradientGeometry } = gradient;
    assert.deepEqual(strokeGeometry, gradientGeometry, "Editing the stroke paint must preserve the stroke geometry");
    assert.deepEqual(patterned.fill, applied, "Editing the stroke paint must preserve the fill");
    assert.equal(strokePaint.kind, "pattern");
    assert.equal(strokePaint.asset, applied.asset);
    await draw.key(`${mod}+z`);
    assert.deepEqual((await attributes()).stroke.paint, gradientPaint);
    await draw.key(`${mod}+Shift+z`);
    assert.deepEqual((await attributes()).stroke, patterned.stroke);
    const { fill: fillOpacity, stroke: strokeOpacity } = patternFixture.paintOpacity;
    await draw.field("fill.alpha", String(fillOpacity));
    await draw.field("stroke.paint.alpha", String(strokeOpacity));
    const faded = await attributes();
    assert.deepEqual(faded.fill, { ...patterned.fill, opacity: fillOpacity });
    assert.deepEqual(faded.stroke, { ...patterned.stroke, paint: { ...strokePaint, opacity: strokeOpacity } });
    assert.deepEqual(await readPatternPreview("fill"), originalPreview, "Paint opacity must leave the source thumbnail intact");
    assert.deepEqual(await readPatternPreview("stroke"), originalPreview, "Both pattern pickers must show the same verified original");
    await draw.key(`${mod}+z`);
    const undoneOpacity = await attributes();
    assert.deepEqual(undoneOpacity.fill, faded.fill);
    assert.deepEqual(undoneOpacity.stroke, patterned.stroke);
    await draw.key(`${mod}+Shift+z`);
    assert.deepEqual((await attributes()).stroke, faded.stroke);
    const svgOpacity = await draw.page.evaluate(svg => {
      const document = new DOMParser().parseFromString(svg, "image/svg+xml");
      const patterns = new Set([...document.querySelectorAll("pattern")].map(tile => `url(#${tile.id})`));
      const values = [...document.querySelectorAll("[fill], [stroke]")].flatMap(element => ["fill", "stroke"]
        .filter(paint => patterns.has(element.getAttribute(paint)))
        .map(paint => Number(element.getAttribute(`${paint}-opacity`) ?? 1)));
      return [...new Set(values)].sort((first, second) => first - second);
    }, await draw.exportSvg());
    assert.deepEqual(svgOpacity, [fillOpacity, strokeOpacity]);
    await panel.locator('[id$="drawing-inspector.fillEnabled.input"]').first().click({ timeout: 15000 });
    const isolated = await attributes();
    assert.equal(isolated.fill ?? null, null);
    assert.deepEqual(isolated.stroke, faded.stroke);
    await expectSvgTile();
    return { dimensions, fill: applied.kind, paintedAndReplayed: true, svgPattern: true, strokeHandleReplayed: true, strokePaintReplayed: true, svgStrokePattern: true, svgOpacity };
  },
  async gradientHandles(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    const panel = await draw.inspector();
    await panel.locator('[data-ui-node-key="drawing-inspector.fill.type"][role="combobox"]').first().click();
    await draw.page.getByRole("option", { name: labels.linearGradient, exact: true }).click();
    const [[x0, y0], [, y1]] = fixture.shapes.first;
    await draw.key("v");
    await draw.click([0.5, 0.2]);
    await draw.counts(1, 0);
    const sample = png => gradientInteriorV1(png, fixture.shapes.first);
    const current = async () => sample(await canvasPixelsV1(draw.canvas));
    let held;
    const committed = await draw.reversible("gradient handle", async before => {
      const original = await sample(before);
      await draw.key("v");
      await draw.click(draw.centre(fixture.shapes.first));
      await draw.counts(1, 1);
      assert(gradientPreviewMatchesV1(original, await current()), "Selection must leave the sampled fill unchanged");
      held = await draw.drag([x0, (y0 + y1) / 2], [x0, y0], [0, 0], async () => {
        let previous;
        for (let attempt = 0; attempt < 40; attempt++) {
          const patch = await current();
          if (previous && gradientPreviewChangedV1(original, patch) && gradientPreviewMatchesV1(previous, patch)) return patch;
          previous = patch;
          await delay(150);
        }
        throw Error("The fill did not settle on a changed gradient while the pointer was held");
      });
    });
    assert(gradientPreviewMatchesV1(held, await sample(committed)), "The committed gradient must match the held preview");
    return { liveInteriorChanged: true, committedPreviewMatched: true };
  },
  async contextMenus(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.shapes.second, 2);
    const rows = await draw.layersPanel();
    await rows.first().click();
    await rows.nth(1).click({ modifiers: [mod] });
    await draw.counts(2, 2);
    const [[x0, y0], [x1, y1]] = fixture.shapes.first;
    await draw.click([(x0 + x1) / 2, (y0 + y1) / 2], { button: "right" });
    await draw.page.getByRole("menuitem").first().waitFor();
    await draw.page.getByRole("menuitem", { name: new RegExp(labels.zoomFit) }).waitFor();
    await draw.counts(2, 2);
    await draw.page.keyboard.press("Escape");
    await (await draw.layersPanel()).first().click({ button: "right" });
    await draw.page.getByRole("menuitem").first().waitFor();
    await draw.page.keyboard.press("Escape");
  },
  async clipboard(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await (await draw.layersPanel()).first().click();
    await draw.key(`${mod}+c`);
    await draw.key(`${mod}+v`);
    await draw.counts(2, 1);
    await draw.key(`${mod}+z`);
    await draw.counts(1);
    await draw.key(`${mod}+Shift+z`);
    await draw.counts(2);
    await draw.key(`${mod}+z`);
    await draw.counts(1);
    const layers = async () => JSON.parse(await draw.saved()).layers;
    const [source] = await layers();
    assert(source.rect && source.transform, "The original rectangle has geometry and a transform");
    await draw.key(`${mod}+Shift+v`);
    await draw.counts(2, 1);
    const assertInPlace = copies => {
      for (const copy of copies) {
        assert.deepEqual(copy.rect, source.rect);
        assert.deepEqual(copy.transform, source.transform);
      }
    };
    const copied = (await layers()).filter(layer => layer.id !== source.id);
    assert.equal(copied.length, 1);
    assertInPlace(copied);
    const [[x0, y0], [x1, y1]] = fixture.shapes.first;
    await draw.click([(x0 + x1) / 2, (y0 + y1) / 2], { button: "right" });
    await draw.page.locator('[role="menuitem"][aria-haspopup="menu"]').first().hover();
    await draw.page.getByRole("menuitem", { name: labels.pasteInPlace, exact: true }).press("Enter");
    await draw.counts(3, 1);
    const all = await layers();
    assert.equal(new Set(all.map(layer => layer.id)).size, 3);
    assertInPlace(all);
  },
  async zoomAndPan(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    const original = await draw.picture();
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    await draw.page.keyboard.down("Control");
    await draw.page.mouse.wheel(0, -240);
    await draw.page.keyboard.up("Control");
    const zoomed = await draw.picture();
    assert(!zoomed.equals(original), "Zoom changes the picture");
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    await draw.page.mouse.down({ button: "middle" });
    await draw.page.mouse.move(...await draw.at([0.6, 0.6]), { steps: 8 });
    await draw.page.mouse.up({ button: "middle" });
    assert(!(await draw.picture()).equals(zoomed), "Pan changes the picture");
    await draw.rectangle(fixture.shapes.second, 2);
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    await draw.page.keyboard.press("Shift+1");
    await draw.counts(2);
  },
  rasterOrientation: draw => assertDrawRasterOrientationV1(draw.page, {
    exportCommand: shared.exportCommand, locale, waitForImport: () => draw.counts(1), waitForRestore: () => draw.counts(0),
    output: join(output, "orientation.png"),
  }),
  importAndExport: draw => assertDrawSvgImportRasterV1(draw.page, {
    exportCommand: shared.exportCommand, svg: fixture.svg, colourRgb: fixture.colourRgb,
    waitForImport: () => draw.counts(1), output: join(output, "journey.png"),
  }),
};

Object.assign(journeys, {
  async textInPlace(draw) {
    await draw.changes("text", async () => {
      await draw.key("t");
      await draw.page.waitForFunction(() => document.getElementById("text")?.getAttribute("aria-pressed") === "true", undefined, { timeout: 15000 });
      await draw.click([0.4, 0.4]);
      await draw.page.locator("[data-canvas-text-overlay]").waitFor({ state: "visible", timeout: 15000 });
      await draw.page.keyboard.type(fixture.typed);
      await draw.page.keyboard.press(`${mod}+Enter`);
      await draw.counts(1);
    });
    assert((await draw.saved()).includes(fixture.typed), "The typed text, umlauts included, is saved");
    await draw.key("v");
    await draw.page.mouse.dblclick(...await draw.at([0.41, 0.4]));
    await draw.page.locator("[data-canvas-text-overlay]").waitFor({ state: "visible", timeout: 15000 });
    await draw.page.keyboard.press(`${mod}+a`);
    await draw.page.keyboard.type("edited");
    await draw.page.keyboard.press(`${mod}+Enter`);
    assert((await draw.saved()).includes("edited"), "A double click edits the text in place");
    await draw.counts(1);
  },
  async brushAndEraser(draw) {
    const [first, ...rest] = fixture.pencil;
    const stroke = async () => {
      await draw.page.mouse.move(...await draw.at(first));
      await draw.page.mouse.down();
      for (const point of rest) await draw.page.mouse.move(...await draw.at(point), { steps: 6 });
      await draw.page.mouse.up();
    };
    await draw.changes("brush", async () => { await draw.key("k"); await stroke(); await draw.counts(1); });
    await draw.changes("eraser", async () => { await draw.key("e"); await draw.drag([0.68, 0.55], [0.68, 0.85]); });
  },
  async effectsAndMask(draw) {
    await draw.rectangle(fixture.overlap[0], 1);
    await draw.rectangle(fixture.overlap[1], 2);
    await (await draw.layersPanel()).first().click();
    await draw.changes("blur", async () => { await (await draw.layersPanel()).first().click(); await draw.field("layerBlur.input", "8"); });
    await draw.selectAll();
    await draw.key(`${mod}+g`);
    await draw.counts(1, 1);
    await draw.changes("mask", async () => {
      await draw.selectAll();
      await draw.counts(1, 1);
      await (await draw.inspector()).getByRole("combobox").and(draw.page.locator('[id$="drawing-inspector.maskMode.input"]')).click();
      await draw.page.getByRole("option", { name: labels.clippingMask, exact: true }).click();
    });
  },
  async pathPreview(draw) {
    await draw.rectangle(fixture.overlap[0], 1);
    await draw.rectangle(fixture.overlap[1], 2);
    const beforeApply = await draw.picture();
    await draw.selectAll();
    await draw.counts(2, 2);
    await draw.inspector();
    const document = await draw.saved();
    const [[left, top], [right]] = fixture.overlap[0];
    const [x, y] = await draw.at([left + 0.04, top - 0.02]);
    const [endX, endY] = await draw.at([right - 0.04, top + 0.02]);
    const outline = () => draw.page.screenshot({ clip: { x, y, width: endX - x, height: endY - y }, scale: "css", timeout: 5000 });
    const before = await outline();
    await draw.row("boolean.union");
    const deadline = Date.now() + 15000;
    let previewed = false;
    while (!previewed && Date.now() < deadline) {
      await delay(100);
      previewed = !(await outline()).equals(before);
    }
    assert(previewed, "The union is previewed on the canvas");
    assert.equal(await draw.saved(), document, "A preview leaves the document intact");
    await draw.row("boolean.apply");
    await draw.counts(3);
    const appliedPicture = await draw.picture();
    const appliedDocument = await draw.saved();
    assert.notEqual(appliedDocument, document, "Apply changes the saved document");
    await draw.key(`${mod}+z`);
    await draw.counts(2);
    await draw.picture(next => next.equals(beforeApply));
    assert.equal(await draw.saved(), document, "One undo removes the applied operation from the document");
    await draw.key(`${mod}+z`);
    await draw.counts(1);
    await draw.key(`${mod}+Shift+z`);
    await draw.counts(2);
    await draw.key(`${mod}+Shift+z`);
    await draw.counts(3);
    await draw.picture(next => next.equals(appliedPicture));
    assert.equal(await draw.saved(), appliedDocument, "Redo restores the applied operation");
  },
  async alignSelection(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.overlap[1], 2);
    await draw.changes("align", async () => {
      await draw.selectAll();
      await (await draw.inspector()).getByText(labels.alignLeft, { exact: true }).first().click();
    });
  },
  async styleTransfer(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await (await draw.layersPanel()).first().click();
    await draw.recolour();
    await draw.rectangle(fixture.shapes.second, 2);
    const source = draw.centre(fixture.shapes.first), target = draw.centre(fixture.shapes.second);
    const select = async point => { await draw.key("a"); await draw.click(point); await draw.counts(2, 1); };
    await draw.changes("paste style", async () => {
      await select(source);
      await draw.key(`${mod}+Alt+c`);
      await select(target);
      await draw.key(`${mod}+Alt+v`);
    });
    await draw.key(`${mod}+z`);
    await draw.changes("eyedropper", async () => {
      await select(target);
      await draw.key("i");
      await draw.click(source);
    });
  },
  async groupAndUngroup(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    await draw.rectangle(fixture.shapes.second, 2);
    await draw.selectAll();
    await draw.counts(2, 2);
    await draw.key(`${mod}+g`);
    await draw.counts(1, 1);
    await draw.changes("group move", async () => {
      await draw.key("v");
      await draw.click(draw.centre(fixture.shapes.first));
      await draw.counts(1, 1);
      await draw.drag(draw.centre(fixture.shapes.first), [0.4, 0.7]);
    });
    await draw.key("v");
    await draw.click([0.4, 0.63]);
    await draw.counts(1, 1);
    await draw.key(`${mod}+Shift+g`);
    await draw.counts(2);
  },
  async viewerRole(draw) {
    await draw.rectangle(fixture.shapes.first, 1);
    const document = await draw.saved();
    await draw.page.locator('[id="playground.navbar.roles.viewer"]').first().click({ timeout: 15000 });
    const canvas = draw.page.locator('[data-surface-role="viewer"] canvas:visible').first();
    await canvas.waitFor({ state: "visible", timeout: 15000 });
    assert(!await draw.page.locator('[id="shapeRect"]').first().isVisible(), "The viewer has no Rectangle tool");
    const bounds = await canvas.boundingBox();
    assert(bounds, "Visible viewer canvas required");
    const [[x0, y0], [x1, y1]] = fixture.shapes.second;
    await draw.page.keyboard.press("r");
    await draw.page.mouse.move(bounds.x + x0 * bounds.width, bounds.y + y0 * bounds.height);
    await draw.page.mouse.down();
    await draw.page.mouse.move(bounds.x + x1 * bounds.width, bounds.y + y1 * bounds.height, { steps: 12 });
    await draw.page.mouse.up();
    await draw.page.locator('[id="playground.navbar.roles.editor"]').first().click({ timeout: 15000 });
    await draw.canvas.waitFor({ state: "visible", timeout: 30000 });
    assert.equal(await draw.saved(), document);
  },
  async keyboardDrawing(draw) {
    const press = async (...keys) => { for (const key of keys) await draw.key(key); };
    const crosshair = draw.page.locator("[data-canvas-keyboard-cursor]").first();
    await press("p");
    await draw.keyboardReady("pen");
    await press("ArrowRight");
    await crosshair.waitFor({ state: "attached", timeout: 15000 });
    await press("Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Shift+ArrowDown", "Shift+ArrowDown", "Enter", "Escape");
    await draw.counts(1);
    await press("b");
    await draw.keyboardReady("pencil");
    await press("ArrowLeft", "Shift+ArrowLeft", "Enter", "Shift+ArrowDown", "Shift+ArrowRight", "Enter");
    await draw.counts(2);
    assert.equal(await crosshair.getAttribute("data-canvas-keyboard-cursor"), "up");
    await press("Escape");
    await crosshair.waitFor({ state: "detached", timeout: 15000 });
    await draw.counts(2);
  },
  clipboardSource: draw => clipboardSourceJourneyV1(draw, { locale, mod, exportCommand: shared.exportCommand, anchor: fixture.shapes.first }),
  async keyboardShapeModifiers(first) {
    const { moves, modes } = keyboardShapeFixtureV1;
    const checks = {};
    let baseline;
    const inspect = async (draw, mode) => {
      const cursor = draw.page.locator("[data-canvas-keyboard-cursor]").first();
      await draw.key("r");
      await draw.keyboardReady("shapeRect");
      await draw.key("ArrowRight");
      await cursor.waitFor({ state: "attached" });
      await draw.key("Enter");
      await cursor.and(draw.page.locator('[data-canvas-keyboard-cursor="down"]')).waitFor({ state: "attached", timeout: 15000 });
      const start = await cursor.evaluate(element => {
        const style = getComputedStyle(element);
        return [parseFloat(style.left), parseFloat(style.top)];
      });
      const expected = [start[0] + moves.right * moves.stepCss, start[1] + moves.down * moves.stepCss];
      for (let index = 0; index < moves.right; index++) await draw.key("ArrowRight");
      for (let index = 0; index < moves.down; index++) await draw.key("ArrowDown");
      await draw.page.waitForFunction(([x, y]) => {
        const element = document.querySelector("[data-canvas-keyboard-cursor=down]");
        if (!element) return false;
        const style = getComputedStyle(element);
        return Math.abs(parseFloat(style.left) - x) <= .1 && Math.abs(parseFloat(style.top) - y) <= .1;
      }, expected, { timeout: 15000 });
      await draw.key(mode.release);
      await draw.counts(1, 1);
      const canvas = await draw.canvas.boundingBox();
      assert(canvas, "Keyboard mode requires a visible canvas");
      const press = { start, expected, canvas };
      if (baseline) assert.deepEqual(press, baseline, "Every mode must begin at the same camera and viewport");
      else baseline = press;

      const save = async () => JSON.parse(await draw.saved());
      const saved = await save(), bounds = keyboardShapeBoundsV1(saved);
      if (mode.name === "free") {
        const list = draw.page.locator('[data-surface-role="editor"] [data-canvas-outline] [role="listbox"]').first();
        await list.focus();
        assert(await list.evaluate(element => element.ownerDocument.activeElement === element), "The canvas outline must own keyboard focus before undo");
        await draw.page.keyboard.press(`${mod}+z`);
        await list.waitFor({ state: "detached" });
        await draw.page.waitForFunction(() => {
          const surface = document.querySelector('[data-surface-role="editor"] [data-drawing-surface]');
          return surface !== null && document.activeElement === surface;
        }, undefined, { timeout: 15000 });
      } else {
        await draw.key(`${mod}+z`);
      }
      await draw.counts(0);
      assert.equal((await save()).layers.length, 0, "One undo removes the keyboard rectangle");
      await draw.key(`${mod}+Shift+z`);
      await draw.counts(1);
      const restored = await save();
      assert.deepEqual(restored.layers[0].rect, saved.layers[0].rect, "Redo restores the authored rectangle");
      assert.deepEqual(restored.layers[0].transform, saved.layers[0].transform, "Redo restores its authored transform");

      await draw.selectAll();
      await draw.counts(1, 1);
      await draw.recolour();
      const png = "keyboard-" + mode.name + ".png";
      await draw.exportPng(png);
      const rendered = await renderedColourBoundsV1(readFileSync(join(output, png)), fixture.colour);
      assertKeyboardShapePixelsV1(bounds, rendered, mode.name);
      assert.equal(await draw.page.evaluate(() => window.__drawKeyboardShapePointers), 0, "The drawing surface must never receive pointer input");
      checks[mode.name] = { bounds, rendered };
    };

    await inspect(first, modes[0]);
    for (const mode of modes.slice(1)) {
      const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1000 }, acceptDownloads: true });
      const errors = [];
      try {
        await inspect(await open(await context.newPage(), errors, "keyboardShapeModifiers"), mode);
        assert.equal(errors.length, 0, errors.join("\n"));
      } finally {
        await context.close();
      }
    }
    const bounds = Object.fromEntries(Object.entries(checks).map(([name,value])=>[name,value.bounds]));
    assertKeyboardShapeBoundsV1(bounds.free, bounds);
    return checks;
  },
  async keyboardOnly(draw) {
    const surface = draw.page.locator("[data-drawing-surface]").first();
    const list = draw.page.getByRole("listbox", { name: labels.outline, exact: true }).first();
    const options = list.getByRole("option");
    await surface.focus();
    await draw.key("r");
    await draw.keyboardReady("shapeRect");
    await draw.key("Enter");
    await draw.counts(1, 1);
    await draw.key("o");
    await draw.keyboardReady("shapeEllipse");
    await draw.key("Enter");
    await draw.counts(2, 1);
    await draw.key("v");
    await list.focus();
    assert.equal(await options.count(), 2, "Every layer is an option");
    assert((await options.nth(0).textContent()).includes(labels.rectangle), "An unnamed layer is named by its kind");
    assert((await options.nth(1).textContent()).includes(labels.ellipse));
    assert((await list.boundingBox()).width > 8, "The focused outline is visible");
    await draw.page.keyboard.press("Home");
    await draw.page.keyboard.press(" ");
    await draw.counts(2, 2);
    assert.equal(await list.locator('[role="option"][aria-selected="true"]').count(), 2, "Space adds to the selection");
    await draw.page.keyboard.press("Shift+F10");
    await draw.page.getByRole("menu").first().waitFor({ timeout: 15000 });
    await draw.page.keyboard.press("Escape");
    await list.focus();
    await draw.page.keyboard.press("Escape");
    assert(await surface.evaluate(element => element === document.activeElement), "Escape returns to the canvas");
    await draw.key("Escape");
    await draw.counts(2);
    await draw.page.locator('[data-canvas-outline] [role="status"]').filter({ hasText: labels.nothingSelected }).waitFor({ state: "attached", timeout: 15000 });
    await draw.key(`${mod}+z`);
    await draw.page.locator("[data-semio-announcer]").filter({ hasText: labels.undo }).waitFor({ state: "attached", timeout: 15000 });
    await surface.focus();
    await draw.key("Tab");
    assert(!await surface.evaluate(element => element === document.activeElement), "Tab leaves a canvas without a selection");
  },
});

const activate = async (draw, tool) => {
  if (tool.key) return draw.key(tool.key);
  await draw.page.getByRole("button", { name: tool.name[locale], exact: true }).first().focus();
  await draw.page.keyboard.press("Enter");
};
const press = async (draw, keys) => { for (const key of keys) await draw.key(key); };
const twoShapes = async draw => {
  await press(draw, ["r", "Enter"]);
  await draw.counts(1);
  await press(draw, ["o", "Enter"]);
  await draw.counts(2);
};
const outline = draw => draw.page.locator("[data-canvas-outline] [role=\"listbox\"]").first();

Object.assign(journeys, Object.fromEntries(fixture.drawingTools.map(tool => [`keyboard_${tool.tool}`, async draw => {
  await activate(draw, tool);
  await draw.keyboardReady(tool.tool);
  await press(draw, tool.keys);
  await draw.counts(1);
  if (tool.followUp) {
    await activate(draw, tool.followUp);
    await draw.keyboardReady(tool.followUp.tool);
    await press(draw, tool.followUp.keys);
    await draw.counts(2);
    await draw.key(`${mod}+z`);
    await draw.counts(1);
  }
  await draw.key(`${mod}+z`);
  await draw.counts(0);
}])));

Object.assign(journeys, {
  async keyboard_text(draw) {
    await press(draw, ["t", "ArrowUp", "Enter"]);
    await draw.page.keyboard.type(fixture.typed);
    await draw.page.keyboard.press("Escape");
    await draw.counts(1);
    assert((await draw.saved()).includes(fixture.typed), "Typed text is saved");
  },
  async keyboard_selectMarquee(draw) {
    await twoShapes(draw);
    await press(draw, ["v", `${mod}+Shift+a`]);
    await outline(draw).focus();
    await draw.page.keyboard.press(" ");
    await draw.counts(2, 1);
  },
  async keyboard_selectLasso(draw) {
    await twoShapes(draw);
    await activate(draw, { name: fixture.toolNames.selectLasso });
    await press(draw, [`${mod}+a`]);
    await draw.counts(2, 2);
    await draw.changes("lasso nudge", async () => draw.key("Shift+ArrowRight"));
  },
  async keyboard_selectDirect(draw) {
    await twoShapes(draw);
    await draw.key("a");
    await draw.changes("direct nudge", async () => draw.key("Shift+ArrowRight"));
  },
  async keyboard_transformMove(draw) {
    await twoShapes(draw);
    await activate(draw, { name: fixture.toolNames.transformMove });
    await draw.changes("pan tool nudge", async () => draw.key("Shift+ArrowDown"));
  },
  async keyboard_editNodes(draw) {
    await press(draw, ["p", "ArrowUp", "Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Shift+ArrowDown", "Enter", "Escape", "Escape"]);
    await draw.counts(1);
    await draw.key("n");
    await outline(draw).focus();
    assert.equal(await outline(draw).getByRole("option").count(), 3, "The outline lists the anchor points");
    await draw.page.keyboard.press("Enter");
    await draw.changes("point nudge", async () => draw.key("Shift+ArrowRight"));
  },
  async keyboard_eraser(draw) {
    await press(draw, ["k", "ArrowLeft", "Shift+ArrowLeft", "Enter", "Shift+ArrowRight", "Shift+ArrowRight", "Enter", "Escape"]);
    await draw.counts(1);
    await draw.key("e");
    await draw.changes("erase", async () => press(draw, ["ArrowUp", "Shift+ArrowUp", "Enter", "Shift+ArrowDown", "Shift+ArrowDown", "Enter", "Escape"]));
  },
  async largeDrawing(draw) {
    const { columns, rows, cell } = fixture.large;
    const rects = Array.from({ length: columns * rows }, (_, index) => `<rect x="${(index % columns) * cell}" y="${Math.floor(index / columns) * cell}" width="${cell - 4}" height="${cell - 4}" fill="${fixture.colour}"/>`);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${columns * cell} ${rows * cell}">${rects.join("")}</svg>`;
    const command = await openCommandRow(draw.page, { ...shared.exportCommand, command: "importDocument" });
    const [chooser] = await Promise.all([draw.page.waitForEvent("filechooser", { timeout: 30000 }), command.click()]);
    const started = Date.now();
    await chooser.setFiles({ name: "large.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) });
    await draw.page.waitForFunction(count => [...document.querySelectorAll("[data-canvas-outline] [role=\"option\"]")].some(option => Number(option.getAttribute("aria-setsize")) >= count), columns * rows, { timeout: 180000 });
    const measurements = { layers: columns * rows, importMs: Date.now() - started };
    const frames = async act => {
      await draw.page.evaluate(() => {
        window.__drawFrames = [];
        let last = performance.now();
        const tick = now => { window.__drawFrames.push(now - last); last = now; window.__drawFrame = requestAnimationFrame(tick); };
        window.__drawFrame = requestAnimationFrame(tick);
      });
      await act();
      return draw.page.evaluate(() => {
        cancelAnimationFrame(window.__drawFrame);
        const sorted = window.__drawFrames.slice(1).sort((left, right) => left - right);
        const quantile = share => sorted.length ? Math.round(sorted[Math.ceil(sorted.length * share) - 1]) : null;
        return { frames: sorted.length, p50: quantile(0.5), p95: sorted.length >= 20 ? quantile(0.95) : null, max: quantile(1) };
      });
    };
    await draw.page.mouse.move(...await draw.at([0.5, 0.5]));
    measurements.pan = await frames(async () => {
      await draw.page.mouse.down({ button: "middle" });
      await draw.page.mouse.move(...await draw.at([0.8, 0.7]), { steps: 60 });
      await draw.page.mouse.up({ button: "middle" });
    });
    measurements.zoom = await frames(async () => {
      await draw.page.keyboard.down("Control");
      for (let step = 0; step < 20; step++) await draw.page.mouse.wheel(0, step < 10 ? -60 : 60);
      await draw.page.keyboard.up("Control");
    });
    await draw.page.keyboard.press("Shift+1");
    await draw.key("v");
    await draw.picture();
    const before = await draw.picture();
    const target = await renderedColourTargetV1(before, fixture.colour);
    await draw.click(target);
    await draw.counts(1, 1);
    const end = [target[0] + (target[0] < 0.5 ? 0.1 : -0.1), target[1]];
    measurements.drag = await frames(async () => draw.drag(target, end));
    assert(!(await draw.picture()).equals(before), "The dragged layer moves");
    return measurements;
  },
});

const reloadPinnedDraw = async draw => {
  await navigateDrawRelease(draw.page, () => draw.page.reload({ waitUntil: "domcontentloaded", timeout: 60000 }));
  await waitForDrawReady(draw.page);
  await draw.canvas.waitFor({ state: "visible", timeout: 30000 });
};

Object.assign(journeys, {
  canvasRetirement: draw => canvasRetirementJourneyV1(draw),
  tabHandover: draw => tabHandoverJourneyV1(draw, { url, manifestUrl, pin: releasePin, validate: validateReleasePinV1, ready: shared.ready, shapes: fixture.shapes }),
  cropRaster: draw => cropJourneyV1(draw, { locale, output, exportCommand: shared.exportCommand,
    settle: () => settleDrawSaveV1(draw.page), reload: () => reloadPinnedDraw(draw),
  }),
  cropRasterPicker: draw => cropJourneyV1(draw, { locale, exportCommand: shared.exportCommand, input: "picker",
    settle: () => settleDrawSaveV1(draw.page), reload: () => reloadPinnedDraw(draw),
  }),
  coalescedPen: draw => coalescedPenJourneyV1(draw, fixture.colour),
  brushPressure: draw => pressureJourneyV1(draw, fixture.colour, () => reloadPinnedDraw(draw)),
  mobileTouch: draw => touchPinchJourneyV1(draw, fixture.colour, {
    settle: () => settleDrawSaveV1(draw.page),
    reload: () => reloadPinnedDraw(draw),
  }),
});

const gpuArgs = gpuBackend === "software" ? ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] : [];
let browser;
let cancelled = false;
const cancel = () => {
  cancelled = true;
  process.exitCode = 1;
  void browser?.close().catch(() => undefined);
};
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  assert(!only || Object.hasOwn(journeys, only), `Unknown journey ${only}`);
  if (only === "tabHandover") assert(releaseVersion && manifestSha256 && blankStart, "Two-tab handover requires --release-version, --manifest-sha256 and --blank-start");
  if (only === "brushPressure") assert(releaseVersion && manifestSha256 && blankStart, "Brush pressure requires --release-version, --manifest-sha256 and --blank-start");
  if (only === "mobileTouch") assert(releaseVersion && manifestSha256 && blankStart, "Mobile touch requires --release-version, --manifest-sha256 and --blank-start");
  if (only === "keyboardShapeModifiers") assert(releaseVersion && manifestSha256 && blankStart, "Keyboard shape modifiers require --release-version, --manifest-sha256 and --blank-start");
  if (only === "clipboardSource") assert(releaseVersion && manifestSha256 && blankStart, "Clipboard source requires --release-version, --manifest-sha256 and --blank-start");
  if (only === "gradientHandles") assert(releaseVersion && manifestSha256 && blankStart, "Gradient handles require --release-version, --manifest-sha256 and --blank-start");
  if (only === "patternPreview") assert(releaseVersion && manifestSha256 && blankStart, "Pattern previews require --release-version, --manifest-sha256 and --blank-start");
  if (only === "canvasRetirement") assert(releaseVersion && manifestSha256 && blankStart, "Canvas retirement requires --release-version, --manifest-sha256 and --blank-start");
  if (releaseVersion !== undefined) {
    const response = await fetch(manifestUrl, { redirect: "error", cache: "no-store", signal: AbortSignal.timeout(15000) });
    assert(response.ok, `Draw release preflight returned HTTP ${response.status}`);
    const releaseInventory = parseReleaseManifestV1(await response.arrayBuffer(), manifestSha256);
    releasePin = { ...validateReleasePinV1(releaseInventory, { version: releaseVersion }), manifestSha256 };
    report.release = releasePin;
  }
  if (cancelled) throw Error("Draw browser acceptance cancelled before launch");
  browser = browserEngine === "webkit" ? await webkit.launch()
    : await chromium.launch({ headless: true, args: [...gpuArgs, "--enable-unsafe-webgpu"] });
  report.browserVersion = browser.version();
  for (const [name, journey] of Object.entries(journeys)) {
    if (cancelled) break;
    if (["tabHandover", "brushPressure", "mobileTouch", "keyboardShapeModifiers", "clipboardSource", "patternPreview", "canvasRetirement", "cropRasterPicker"].includes(name) && only !== name) continue;
    if (only && name !== only) continue;
    const errors = [], row = { name, passed: false };
    report.journeys.push(row);
    let context, page;
    try {
      context = await browser.newContext({ locale, viewport: name === "mobileTouch" ? touchFixture.viewport : { width: 1600, height: 1000 }, ...(name === "mobileTouch" ? { isMobile: true, hasTouch: true, deviceScaleFactor: 1 } : {}), acceptDownloads: true });
      page = await context.newPage();
      if (name === "brushPressure") await page.clock.install();
      row.measurements = await journey(await open(page, errors, name));
      assert.equal(errors.length, 0, errors.join("\n"));
      row.passed = true;
    } catch (error) {
      row.failure = error instanceof Error ? error.stack ?? error.message : String(error);
      row.errors = errors;
      row.editor = await page?.evaluate(() => {
        const panel = document.getElementById("framework.panelTab.framework.panel.inspection");
        return {
          status: document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent,
          inspectorRows: Array.from(panel?.querySelectorAll('[role="treeitem"]') ?? [], item => item.id).filter(Boolean).slice(0, 100),
        };
      }).catch(() => undefined);
      await page?.screenshot({ path: join(output, `${name}.png`), timeout: 5000 }).catch(() => undefined);
      process.exitCode = 1;
    } finally {
      await context?.close().catch(() => undefined);
      save();
      console.log(`[draw-journeys] ${name} ${row.passed ? "passed" : "FAILED"}`);
    }
  }
} catch (error) {
  report.failure = error instanceof Error ? error.message : String(error);
  process.exitCode = 1;
  console.error(error);
} finally {
  save();
  await browser?.close().catch(() => undefined);
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
