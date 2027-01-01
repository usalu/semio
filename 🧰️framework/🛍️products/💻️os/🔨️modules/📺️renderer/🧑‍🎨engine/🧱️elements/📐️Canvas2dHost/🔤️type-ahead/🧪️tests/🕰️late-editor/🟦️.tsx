/** 🕰️ Law: words typed for a text whose editor is late stay, whatever the person does next, until they are refused once more. */
import { afterAll, beforeAll, expect, jest, test } from "bun:test";
import { JSDOM } from "jsdom";

const page = new JSDOM("<!doctype html><body></body>", { pretendToBeVisual: true });
const kept: Record<string, unknown> = {};
for (const name of ["window", "document", "navigator", "Node", "Element", "HTMLElement", "HTMLCanvasElement", "HTMLTextAreaElement", "Event", "KeyboardEvent", "MouseEvent", "PointerEvent", "getComputedStyle", "IS_REACT_ACT_ENVIRONMENT"]) kept[name] = (globalThis as Record<string, unknown>)[name];
beforeAll(() => {
  for (const name of Object.keys(kept)) (globalThis as Record<string, unknown>)[name] = name === "window" ? page.window : name === "IS_REACT_ACT_ENVIRONMENT" ? true : (page.window as unknown as Record<string, unknown>)[name] ?? page.window.MouseEvent;
});
afterAll(() => Object.assign(globalThis, kept));

async function host() {
  const React = await import("../../../../⚛️react-port/🟦️.ts");
  const { act } = await import("react");
  const { useCanvasTypeAheadV1, CANVAS_TYPE_AHEAD_MILLISECONDS } = await import("../../🟦️.tsx");
  const labels = { name: "Drawing", kept: "kept", tooLong: "too long", late: "late", retry: "retry", resume: "continue editing", copy: "copy", copied: "copied", copyFailed: "copy failed", discard: "discard" };
  function Host() {
    const surface = React.useRef<HTMLDivElement>(null);
    const typeAhead = useCanvasTypeAheadV1({ surface, camera: { current: { x: 0, y: 0, zoom: 1 } } as never, ahead: { release: true, boxes: [] }, editing: false, labels });
    return React.createElement("div", { ref: surface, tabIndex: 0 }, React.createElement("canvas", { onPointerUp: () => typeAhead.physicalPress("release", 0, 0) }), typeAhead.element);
  }
  const container = document.body.appendChild(document.createElement("div"));
  const root = React.createRoot(container);
  act(() => root.render(React.createElement(Host)));
  const canvas = container.querySelector("canvas")!, field = container.querySelector("textarea")!;
  return {
    field,
    said: () => container.querySelector('[role="alert"]')?.textContent ?? null,
    release: () => act(() => void canvas.dispatchEvent(new page.window.MouseEvent("pointerup", { bubbles: true, button: 0 }))),
    type: (words: string) => { field.value = words; },
    escape: () => act(() => void field.dispatchEvent(new page.window.KeyboardEvent("keydown", { key: "Escape", bubbles: true }))),
    elsewhere: () => act(() => void document.body.dispatchEvent(new page.window.MouseEvent("pointerdown", { bubbles: true }))),
    wait: (turns: number) => act(() => void jest.advanceTimersByTime(turns * CANVAS_TYPE_AHEAD_MILLISECONDS)),
    end: () => { act(() => root.unmount()); container.remove(); },
  };
}

test("Escape and a press elsewhere keep typed words; a second Escape drops them", async () => {
  const view = await host();
  try {
    for (const leave of [view.escape, view.elsewhere]) {
      view.release();
      view.type("words");
      leave();
      expect([view.field.value, view.said()]).toEqual(["words", "kept"]);
      view.escape();
      expect(view.field.value).toBe("");
    }
  } finally {
    view.end();
  }
});

test("a late editor is waited for, and what was typed is offered", async () => {
  jest.useFakeTimers();
  const view = await host();
  try {
    view.release();
    view.wait(1);
    view.type("late words");
    view.wait(1);
    expect([view.field.value, view.said()]).toEqual(["late words", "kept"]);
  } finally {
    view.end();
    jest.useRealTimers();
  }
});
