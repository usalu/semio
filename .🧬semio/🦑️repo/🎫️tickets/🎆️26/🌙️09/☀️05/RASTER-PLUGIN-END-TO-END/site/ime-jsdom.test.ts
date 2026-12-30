import { afterEach, expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🔤️text-editor/🧪️tests/🧫️fixtures/🔣️.json";

const dom = new JSDOM("<!doctype html><body></body>", { pretendToBeVisual: true, url: "http://localhost/" });
for (const key of ["window", "document", "navigator", "HTMLElement", "HTMLTextAreaElement", "Element", "Node", "Event", "InputEvent", "KeyboardEvent", "MouseEvent", "getComputedStyle", "requestAnimationFrame", "cancelAnimationFrame"]) {
  Object.defineProperty(globalThis, key, { configurable: true, writable: true, value: key === "window" ? dom.window : (dom.window as any)[key] });
}
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

const { createElement, act } = await import("react");
const { render, fireEvent, cleanup } = await import("@testing-library/react");
const { Paint2dTextEditor } = await import("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🔤️text-editor/🟦️.tsx");
afterEach(cleanup);

for (const close of [...fixture.composition.closes, fixture.composition.cancel]) test("composition close " + close, async () => {
  const { initial, draft, cancel } = fixture.composition;
  const published = { id: "layer:1", value: initial, transform: [1, 0, 0, 1, 0, 0] as const, style: { fontFamily: "Noto Sans", fontSize: 16, lineHeight: 1.2, letterSpacing: 0, color: [0, 0, 0, 1] as const, align: "start" as const }, label: "Text", escape: "cancel" as const, live: true, actions: { input: "input", commit: "commit", cancel: "cancel" } };
  const calls: unknown[][] = [];
  const overlay = (value: (typeof published & { closing?: boolean }) | null) => createElement(Paint2dTextEditor, { published: value, camera: { x: 0, y: 0, zoom: 1 }, viewportWidth: 800, viewportHeight: 600, surface: { current: null }, onDispatch: (action, args) => calls.push([action, args]) });
  const view = render(overlay(published));
  const field = view.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
  fireEvent.compositionStart(field);
  fireEvent.input(field, { target: { value: draft }, isComposing: true });
  expect(field.value).toBe(draft);
  expect(calls).toEqual([]);
  if (close === "publish-null") view.rerender(overlay(null));
  else if (close === "publish-next") view.rerender(overlay({ ...published, id: "layer:2" }));
  else if (close === "publish-close") view.rerender(overlay({ ...published, closing: true }));
  else if (close === "unmount") await act(async () => { view.unmount(); await Promise.resolve(); });
  else if (close === "pointer") fireEvent.pointerDown(document.body);
  else if (close === "blur") {
    const button = document.createElement("button");
    document.body.append(button);
    await act(async () => button.focus());
    button.remove();
  } else fireEvent.keyDown(field, { key: close === cancel ? cancel : "Enter", ctrlKey: close === "control-enter", metaKey: close === "meta-enter" });
  if (close === cancel) expect(calls).toEqual([["cancel", { id: "layer:1" }]]);
  else expect(calls).toEqual([
    ["input", { id: "layer:1", value: draft, typing: "layer:1", selection: [initial.length, initial.length] }],
    ["commit", { id: "layer:1", value: draft, selection: [initial.length, initial.length] }],
  ]);
});
