/** 👆️ Checks trusted Chromium touch against the live Energy monthly chart in the bounded candidate server. */
import {until, type Context} from "./lib.ts";

type Point = {id: number; x: number; y: number};
type Input = {type: string; pointerType: string; trusted: boolean; pointerId: number};
type Probe = {events: Input[]; read: (event: Event) => void};
type ProbedCanvas = HTMLCanvasElement & {chartTouchProbe?: Probe};
type TouchAction = "touchStart" | "touchMove" | "touchEnd" | "touchCancel";
const pointerEvents = ["pointerdown", "pointermove", "pointerup", "pointercancel"];

function trusted(events: Input[], type: string): Input[] {
  return events.filter(event => event.type === type && event.pointerType === "touch" && event.trusted);
}

const text = (value: string | null): string => (value ?? "").replace(/\s+/gu, " ").trim();

/** 📲️ Reads the same source position via mouse, touch and accessibility, then exercises clearing and gesture isolation. */
export async function checkChartTouch(context: Context, locale: "en" | "de"): Promise<void> {
  const {page} = context;
  const observe = (id: string, value: unknown, detail = "") => {
    const name = `${locale}: ${id}`;
    if (!context.check(name, value, detail)) throw new Error(name);
  };
  if (!context.candidate || new URL(page.url()).origin !== new URL(context.url).origin) throw new Error("Chart touch requires the served Energy release candidate");
  const baseline = () => page.evaluate(() => ({points: navigator.maxTouchPoints, coarse: matchMedia("(pointer: coarse)").matches}));
  const desktop = await baseline();
  if (desktop.points !== 0 || desktop.coarse) throw new Error("Chart touch requires an initially non-touch desktop context");

  const surface = page.locator('[data-surface-id*="energy.results.monthly-chart"]').first();
  const canvas = surface.locator("canvas");
  const slider = surface.locator("[data-chart-readout]");
  const tip = surface.locator("[data-chart-readout-tip]");
  const label = surface.locator("[data-chart-readout-label]");
  await canvas.scrollIntoViewIfNeeded();
  const box = await canvas.boundingBox();
  if (!box || box.width < 200 || box.height < 120 || await slider.count() !== 1) throw new Error("Monthly chart has no usable canvas and slider");
  const point = (x: number, y: number, id = 1): Point => ({id, x: Math.round(box.x + x * box.width), y: Math.round(box.y + y * box.height)});
  const outside = point(0.03, 0.03);
  const hitsCanvas = (p: Point) => canvas.evaluate((element: HTMLCanvasElement, {x, y}: Point) => document.elementFromPoint(x, y) === element, p);
  if (!await hitsCanvas(outside)) throw new Error("Outside-plot test point cannot reach the chart canvas");

  const tipText = async () => text(await label.innerText({timeout: 300}).catch(() => ""));
  const spoken = async () => text(await slider.getAttribute("aria-valuetext", {timeout: 1000}));
  await slider.evaluate((element: HTMLElement) => element.blur());
  await page.mouse.move(outside.x, outside.y);
  if (!await until(async () => await tip.count() === 0, 1000)) throw new Error("Initial chart readout did not clear");

  let sample: Point | undefined;
  let expected = "";
  for (const height of [0.6, 0.72, 0.5, 0.4]) {
    const here = point(0.5, height);
    if (!await hitsCanvas(here)) continue;
    await page.mouse.move(here.x, here.y);
    const value = await until(tipText, 650, 50);
    if (!value) continue;
    sample = here;
    expected = value.value;
    break;
  }
  if (!sample || !expected) throw new Error("No visible mouse readout at a reachable chart canvas coordinate");
  const inside = sample;
  await page.mouse.move(outside.x, outside.y);
  if (!await until(async () => await tip.count() === 0, 1000)) throw new Error("Outside-plot pointer did not clear the chart readout");

  const devtools = await page.context().newCDPSession(page);
  let attached = false;
  let emulationAttempted = false;
  let touchesMayBeActive = false;
  const send = async (type: TouchAction, touchPoints: Point[]) => {
    if (touchPoints.length) touchesMayBeActive = true;
    await devtools.send("Input.dispatchTouchEvent", {type, touchPoints});
    touchesMayBeActive = touchPoints.length > 0;
  };
  const tap = async (p: Point) => {
    await send("touchStart", [p]);
    await send("touchEnd", []);
  };
  const settle = () => page.evaluate(() => new Promise<void>(resolve => {
    requestAnimationFrame(() => { requestAnimationFrame(() => resolve()); });
  }));
  const drain = (): Promise<Input[]> => canvas.evaluate((element: ProbedCanvas) => element.chartTouchProbe!.events.splice(0));
  const tapped = (events: Input[]) => trusted(events, "pointerdown").some(down => trusted(events, "pointerup").some(up => up.pointerId === down.pointerId));
  try {
    await canvas.evaluate((element: ProbedCanvas, types: string[]) => {
      const events: Input[] = [];
      const read = (event: Event) => {
        if (event instanceof PointerEvent && event.target === element) events.push({type: event.type, pointerType: event.pointerType, trusted: event.isTrusted, pointerId: event.pointerId});
      };
      for (const type of types) element.addEventListener(type, read, true);
      element.chartTouchProbe = {events, read};
    }, pointerEvents);
    attached = true;
    emulationAttempted = true;
    await devtools.send("Emulation.setTouchEmulationEnabled", {enabled: true, maxTouchPoints: 5});
    await tap(inside);
    const events = await drain();
    observe("trusted tap targets the chart canvas", tapped(events), JSON.stringify(events));
    const selected = await until(tipText, 3000, 50);
    const accessible = await spoken();
    observe("touch reads the visible and accessible value at the pointer position", selected?.value === expected && accessible === expected, JSON.stringify({expected, visible: selected?.value, accessible}));
    const bounds = await canvas.boundingBox();
    const visible = await label.boundingBox();
    observe("touch label stays within the chart viewport", bounds && visible && visible.width > 0 && visible.height > 0 &&
      visible.x >= bounds.x - 1 && visible.y >= bounds.y - 1 &&
      visible.x + visible.width <= bounds.x + bounds.width + 1 && visible.y + visible.height <= bounds.y + bounds.height + 1,
      JSON.stringify({bounds, visible}));
    await context.shot(`chart-touch-value-${locale}`);

    await tap(outside);
    const outsideInput = await drain();
    const cleared = await until(async () => await tip.count() === 0, 1000, 50);
    observe("outside touch clears the value", tapped(outsideInput) && cleared !== null, JSON.stringify(outsideInput));
    if (locale === "en") {
      const initial = await spoken();
      await send("touchStart", [inside]);
      for (const dx of [16, 32, 48, 64]) await send("touchMove", [{...inside, x: inside.x + dx}]);
      await send("touchEnd", []);
      await settle();
      const drag = await drain();
      observe("trusted drag does not select a value", trusted(drag, "pointerdown").length === 1 && trusted(drag, "pointermove").length > 0 &&
        (trusted(drag, "pointerup").length > 0 || trusted(drag, "pointercancel").length > 0) && await tip.count() === 0 && await spoken() === initial, JSON.stringify(drag));

      const fingers = (radius: number): Point[] => [{...inside, x: inside.x - radius}, {...inside, id: 2, x: inside.x + radius}];
      await send("touchStart", fingers(24));
      for (const radius of [32, 42, 52]) await send("touchMove", fingers(radius));
      await send("touchEnd", []);
      await settle();
      const pinch = await drain();
      const contacts = new Set(trusted(pinch, "pointerdown").map(event => event.pointerId));
      observe("trusted two-finger pinch does not select a value", contacts.size === 2 && trusted(pinch, "pointermove").length > 0 &&
        await tip.count() === 0 && await spoken() === initial, JSON.stringify(pinch));
    }
  } finally {
    const cleanupErrors: unknown[] = [];
    const restore = async (operation: () => Promise<unknown>) => {
      try { await operation(); } catch (error) { cleanupErrors.push(error); }
    };
    if (touchesMayBeActive) await restore(() => send("touchCancel", []));
    if (emulationAttempted) await restore(() => devtools.send("Emulation.setTouchEmulationEnabled", {enabled: false}));
    await restore(() => devtools.detach());
    if (attached) await restore(() => canvas.evaluate((element: ProbedCanvas, types: string[]) => {
      const probe = element.chartTouchProbe;
      if (!probe) return;
      for (const type of types) element.removeEventListener(type, probe.read, true);
      delete element.chartTouchProbe;
    }, pointerEvents));
    const restored = await baseline();
    observe("touch emulation is restored", cleanupErrors.length === 0 && restored.points === desktop.points && restored.coarse === desktop.coarse,
      JSON.stringify({desktop, restored, errors: cleanupErrors.map(String)}));
  }
}
