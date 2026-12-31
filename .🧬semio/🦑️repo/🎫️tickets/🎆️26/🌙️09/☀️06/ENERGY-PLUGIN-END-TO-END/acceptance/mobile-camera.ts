/** 🤏️ Drives Energy's 3D preview with real multi-touch events in Chromium's mobile viewport. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {PNG} from "pngjs";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {readFirstVisitFrame} from "./first-visit-frame.ts";
import {ready, until} from "./lib.ts";
import {apart, camera, host, type Camera} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [site, output] = process.argv.slice(2);
assert.ok(site && output, "Expected the Pages and generated output directories");
const {server, url} = await serveStaticSite(resolve(site));
const browser = await chromium.launch({headless: true, args}).catch(error => {server.close(); throw error;});
try {
  const profile = await browser.newContext({locale: "en-GB", viewport: {width: 390, height: 844}, hasTouch: true, isMobile: true});
  const page = await profile.newPage(), devtools = await profile.newCDPSession(page);
  await devtools.send("Emulation.setTouchEmulationEnabled", {enabled: true, maxTouchPoints: 5});
  const failed = {count: 0};
  const context = siteContext(page, `${url}?plugin=energy`, resolve(output), "mobile-camera", failed);
  await page.goto(context.url);
  assert.ok(await ready(context));
  const surface = host(context);
  const geometry = () => surface.getAttribute("data-instances-json", {timeout: 1000}).catch(() => null);
  let observedFrame = "", steadySince = performance.now();
  const steady = await until(async () => {
    const instances = await geometry();
    const frame = await surface.evaluate(readFirstVisitFrame, undefined, {timeout: 1000}).catch(() => null);
    const key = frame && instances && instances !== "[]" ? JSON.stringify([frame, instances]) : "";
    const now = performance.now();
    if (key !== observedFrame) {observedFrame = key; steadySince = now;}
    return key && now - steadySince >= 750 ? instances : null;
  }, 20_000, 150);
  assert.ok(steady?.value, "the starter model finished opening before camera input");
  const before = steady.value;
  const selection = async (): Promise<string[]> => {
    const value = JSON.parse(await surface.getAttribute("data-selection-json", {timeout: 1000}) ?? "{}");
    assert.ok(Array.isArray(value.selectedIds) && value.selectedIds.every((id: unknown) => typeof id === "string"),
      "the preview exposes its selection");
    return value.selectedIds;
  };
  const selectionBefore = await selection();
  const original = await until(async () => await camera(context).catch(() => null), 12_000, 150);
  assert.ok(original?.value);
  const box = await surface.boundingBox();
  assert.ok(box && box.width > 145 && box.height > 100, "the phone has a usable model view");
  const x = Math.round(box.x + box.width / 2), y = Math.round(box.y + box.height / 2);
  assert.ok(await surface.evaluate((element: Element, point: {x: number; y: number}) => element.contains(document.elementFromPoint(point.x, point.y)), {x, y}));
  const describeInput = await surface.evaluate((element: Element) => {
    const observed = new Set<string>();
    const read = (event: Event) => {
      if (event instanceof PointerEvent) observed.add(`${event.type} ${event.pointerType} ${event.isTrusted}`);
    };
    for (const type of ["pointerdown", "pointermove", "pointerup", "pointercancel", "lostpointercapture"]) element.addEventListener(type, read, {capture: true});
    Object.assign(window, {takeModelInput: () => { const input = [...observed]; observed.clear(); return input; }});
    return {touchAction: getComputedStyle(element).touchAction, viewZoom: visualViewport?.scale};
  });
  const glazing = async () => {
    const {width, height, data} = PNG.sync.read(await page.screenshot({animations: "disabled"}));
    let pixels = 0;
    for (let y = Math.floor(height * 0.24); y < height * 0.8; y++) {
      for (let x = 0; x < width; x++) {
        const index = (y * width + x) * 4;
        const [red, green, blue] = data.subarray(index, index + 3);
        if (green! - red! >= 10 && blue! - red! >= 10 && blue! - green! <= 13) pixels++;
      }
    }
    return pixels;
  };
  await context.shot("before");
  const touch = (type: "touchStart" | "touchMove" | "touchEnd", touchPoints: {id: number; x: number; y: number}[]) => devtools.send("Input.dispatchTouchEvent", {type, touchPoints});
  const observed = () => page.evaluate(() => (window as Window & {takeModelInput: () => string[]}).takeModelInput());
  const trusted = (input: string[]) => ["pointerdown", "pointermove", "pointerup"].every(type => input.includes(`${type} touch true`));
  const interaction = () => surface.evaluate((element: Element) => ({
    utility: JSON.parse(element.getAttribute("data-interaction-json") ?? "{}").activeUtility ?? null,
    gestureOpen: element.hasAttribute("data-gesture-open"),
  }));

  const background = Math.round(box.y + box.height / 9);
  const orbitState = await interaction();
  assert.ok(await surface.evaluate((element: Element, point: {x: number; y: number}) => element.contains(document.elementFromPoint(point.x, point.y)), {x, y: background}));
  await touch("touchStart", [{id: 1, x, y: background}]);
  for (const step of [10, 20, 32, 46, 60]) await touch("touchMove", [{id: 1, x: x + step, y: background + step / 3}]);
  await touch("touchEnd", []);
  const turned = await until(async () => {const view = await camera(context); return apart(view.position, original.value!.position) > 0.1 ? view : null;}, 6_000, 100);
  const orbitInput = await observed();
  context.check("trusted one-finger input reaches the model", trusted(orbitInput), JSON.stringify({input: orbitInput, ...describeInput}));
  context.check("one finger orbits the model", turned, JSON.stringify({before: orbitState, after: await interaction(), camera: await camera(context)}));
  const selectionAfterOrbit = await selection();
  context.check("one-finger orbit leaves preview selection intact", JSON.stringify(selectionAfterOrbit) === JSON.stringify(selectionBefore),
    JSON.stringify({before: selectionBefore, after: selectionAfterOrbit}));
  await context.shot("after-orbit");

  const initial = await camera(context), beforePinch = await glazing();
  assert.ok(beforePinch > 100, "the window glazing is visible before navigating");
  await touch("touchStart", [{id: 1, x: x - 24, y}, {id: 2, x: x + 24, y}]);
  for (const radius of [30, 39, 49, 60]) await touch("touchMove", [{id: 1, x: x - radius, y}, {id: 2, x: x + radius, y}]);
  await touch("touchEnd", []);
  const zoomed = await until(async () => { const pixels = await glazing(); return pixels > beforePinch * 1.4 ? pixels : null; }, 6_000, 150);
  context.check("pinch out brings the model closer", zoomed, `${beforePinch} → ${zoomed?.value ?? "unchanged"} glazing pixels`);
  const authored = async () => JSON.parse(await surface.getAttribute("data-camera-json", {timeout: 1000})) as Camera;
  const receipt = await until(async () => {
    const pose = await authored();
    const closer = initial.projection === "orthographic" ? pose.zoom > initial.zoom * 1.01 : apart(pose.position, pose.target) < apart(initial.position, initial.target) * 0.99;
    return closer ? pose : null;
  }, 6_000, 100);
  context.check("pinch publishes the changed model camera", receipt, JSON.stringify({before: initial, viewport: await camera(context), authored: await authored()}));
  const pinchInput = await observed();
  context.check("trusted two-finger input reaches the model", trusted(pinchInput), JSON.stringify({input: pinchInput, ...describeInput}));
  await surface.evaluate((element: HTMLElement) => {
    element.addEventListener("pointerdown", (press: PointerEvent) => {
      element.addEventListener("gotpointercapture", (captured: PointerEvent) => {
        const owner = captured.target;
        if (owner instanceof Element && captured.pointerId === press.pointerId && owner.hasPointerCapture(press.pointerId)) {
          owner.releasePointerCapture(press.pointerId);
        }
      }, {capture: true, once: true});
      element.setPointerCapture(press.pointerId);
    }, {capture: true, once: true});
  });
  await touch("touchStart", [{id: 1, x, y}]);
  await touch("touchMove", [{id: 1, x: x + 1, y}]);
  await touch("touchMove", [{id: 1, x, y}]);
  await touch("touchEnd", []);
  const captureInput = await observed();
  const loss = captureInput.indexOf("lostpointercapture touch true");
  const release = captureInput.indexOf("pointerup touch true");
  context.check("the browser takes capture away before touch release", loss >= 0 && release > loss, JSON.stringify(captureInput));
  const selectionAfterCaptureLoss = await selection();
  context.check("losing pointer capture leaves preview selection intact", JSON.stringify(selectionAfter) === JSON.stringify(selectionAfterCaptureLoss),
    JSON.stringify({before: selectionAfter, after: selectionAfterCaptureLoss}));

  const holdPoint = {x, y};
  assert.ok(await surface.evaluate((element: Element, point: {x: number; y: number}) =>
    element.contains(document.elementFromPoint(point.x, point.y)), holdPoint));
  await touch("touchStart", [{id: 1, ...holdPoint}]);
  await page.waitForTimeout(650);
  await touch("touchEnd", []);
  const holdInput = await observed();
  context.check("trusted long press reaches the model",
    holdInput.includes("pointerdown touch true") && ["pointerup", "pointercancel"].some(type => holdInput.includes(`${type} touch true`)),
    JSON.stringify(holdInput));
  const selectionAfterHold = await selection();
  context.check("long press leaves preview selection intact", JSON.stringify(selectionAfterCaptureLoss) === JSON.stringify(selectionAfterHold),
    JSON.stringify({before: selectionAfterCaptureLoss, after: selectionAfterHold}));
  context.check("camera gestures leave instance geometry intact", Boolean(before) && await geometry() === before);
  const selectionAfter = await selection();
  context.check("pinch leaves preview selection intact", JSON.stringify(selectionAfter) === JSON.stringify(selectionAfterOrbit),
    JSON.stringify({before: selectionAfterOrbit, after: selectionAfter}));
  context.check("the phone has no horizontal page overflow", await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth));
  context.check("no browser errors", !context.errors.length, JSON.stringify(context.errors));
  await context.shot("phone");
  process.exitCode = failed.count ? 1 : 0;
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
