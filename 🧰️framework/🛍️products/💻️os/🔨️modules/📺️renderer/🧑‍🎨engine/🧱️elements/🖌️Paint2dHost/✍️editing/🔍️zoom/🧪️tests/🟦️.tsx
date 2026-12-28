/** 🧪️ The zoom overlay in a DOM: the shared gestures and keys become the fixture's cameras, in English and German. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "../../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔍️zoom/🔣️.json";
import type { ZoomCamera } from "../../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🔍️zoom/🟦️.ts";

const dom = new JSDOM("<!doctype html><body></body>", { pretendToBeVisual: true });
for (const key of ["window", "document", "navigator", "HTMLElement", "Element", "Node", "KeyboardEvent", "MouseEvent", "getComputedStyle", "requestAnimationFrame", "cancelAnimationFrame"]) {
  Object.defineProperty(globalThis, key, { configurable: true, writable: true, value: key === "window" ? dom.window : (dom.window as never)[key] });
}
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
Object.assign(dom.window.HTMLElement.prototype, { setPointerCapture: () => {}, releasePointerCapture: () => {}, hasPointerCapture: () => false });

const { act } = await import("react");
const { createRoot } = await import("react-dom/client");
const { UiI18nProvider } = await import("../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/📚️I18n/⚛️context/🟦️.ts");
const { createUiI18nInstance } = await import("../../../../../../../../../../🔨️modules/🖱️ui/🌐️i18n/🔡️instance/🟦️.ts");
const { ZoomOverlay } = await import("../🟦️.tsx");
const { observedCameraRefV1 } = await import("../../../../📐️Canvas2dHost/📷️camera-math/🟦️.ts");

const [width, height] = fixture.viewport as [number, number];
const container = { current: { getBoundingClientRect: () => ({ left: 0, top: 0, width, height }) } as unknown as HTMLDivElement };

async function mounted(start: number[]) {
  const camera = observedCameraRefV1({ x: start[0]!, y: start[1]!, zoom: start[2]! });
  const instance = createUiI18nInstance({ language: "en", supportedLanguages: ["en", "de"] });
  for (const locale of ["en", "de"]) instance.addBundle(locale, {});
  const published: ZoomCamera[] = [];
  const host = document.body.appendChild(document.createElement("div"));
  const root = createRoot(host);
  await act(async () => root.render(<UiI18nProvider instance={instance}><ZoomOverlay camera={camera} container={container} onCameraChange={(next, ended) => { camera.current = next; if (ended) published.push(next); }} onWheel={() => {}} /></UiI18nProvider>));
  const surface = host.querySelector<HTMLDivElement>("[data-paint2d-zoom]")!;
  return { instance, camera, published, host, surface, unmount: () => act(async () => root.unmount()) };
}

const pointer = (surface: Element, type: string, [x, y]: number[], alt: boolean) => act(async () => {
  const event = new dom.window.MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, altKey: alt, button: 0 });
  Object.defineProperty(event, "pointerId", { value: 1 });
  surface.dispatchEvent(event);
});

const near = (actual: ZoomCamera, expected: number[]) => [actual.x, actual.y, actual.zoom].forEach((value, index) => expect(value).toBeCloseTo(expected[index]!, 9));

test("pointer gestures publish one camera each", async () => {
  for (const row of fixture.gestures) {
    const view = await mounted(row.camera);
    if (!view.surface) throw new Error("The overlay needs an English or German interface language");
    await pointer(view.surface, "pointerdown", row.press, row.alt);
    for (const move of row.moves) await pointer(view.surface, "pointermove", move, row.alt);
    await pointer(view.surface, "pointerup", row.release, row.alt);
    expect(view.published).toHaveLength(1);
    near(view.published[0]!, row.expected);
    await view.unmount();
  }
});

test("keys reach the same cameras", async () => {
  for (const row of fixture.keys) {
    const view = await mounted(row.camera);
    for (const step of row.steps) {
      await act(() => view.instance.changeLanguage(step.locale));
      await act(async () => { view.surface.dispatchEvent(new dom.window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: step.key, shiftKey: step.shift, altKey: step.alt })); });
      if (step.kind !== "ignored") expect(view.host.querySelector('[role="status"]')!.textContent).toBe((step as { text: string }).text);
      if (step.kind === "camera") near(view.camera.current, (step as { cameraAfter: number[] }).cameraAfter);
    }
    await view.unmount();
  }
});

test("a plain arrow pans the view while no zoom area is open", async () => {
  const view = await mounted([0, 0, 2]);
  await act(async () => { view.surface.dispatchEvent(new dom.window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "ArrowRight" })); });
  near(view.camera.current, [20, 0, 2]);
  await view.unmount();
});
