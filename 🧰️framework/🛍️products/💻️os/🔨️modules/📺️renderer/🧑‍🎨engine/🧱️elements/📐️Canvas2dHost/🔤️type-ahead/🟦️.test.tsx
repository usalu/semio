// @vitest-environment jsdom
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useRef } from "react";
import { CANVAS_TYPE_AHEAD_MILLISECONDS, canvasTextAheadV1, useCanvasTypeAheadV1 } from "./🟦️.tsx";

afterEach(cleanup);
it("buffers typing after a text-tool press until the editor takes it", () => {
  let take!: () => string;
  function View() { const surface = useRef<HTMLDivElement>(null); const ahead = useCanvasTypeAheadV1({ surface, camera: { current: { x: 0, y: 0, zoom: 1 } }, ahead: { release: true, boxes: [] }, editing: false, labels: { name: "canvas", kept: "kept", tooLong: "too long", late: "late", retry: "wait", resume: "continue editing", copy: "copy", copied: "copied", copyFailed: "copy failed", discard: "discard" } }); take = ahead.take; return <div ref={surface} tabIndex={0}><canvas onPointerUp={() => ahead.physicalPress("release", 0, 0)} />{ahead.element}</div>; }
  const view = render(<View />);
  const surface = view.container.firstElementChild as HTMLElement;
  act(() => { surface.focus(); surface.querySelector("canvas")!.dispatchEvent(new MouseEvent("pointerup", { bubbles: true, button: 0 })); });
  const field = view.getByRole("textbox");
  expect(document.activeElement).toBe(field);
  fireEvent.input(field, { target: { value: "ac" } });
  expect(take()).toBe("ac");
  expect(take()).toBe("");
  expect(canvasTextAheadV1('[{"role":"meta","textAhead":true}]')).toEqual({ release: true, boxes: [] });
  expect(canvasTextAheadV1("bad")).toEqual({ release: false, boxes: [] });
});

it("offers retained text after a delay and Escape discards it", () => {
  vi.useFakeTimers();
  let take!: () => string;
  function View() { const surface = useRef<HTMLDivElement>(null); const ahead = useCanvasTypeAheadV1({ surface, camera: { current: { x: 0, y: 0, zoom: 1 } }, ahead: { release: true, boxes: [] }, editing: false, labels: { name: "canvas", kept: "kept", tooLong: "too long", late: "late", retry: "wait", resume: "continue editing", copy: "copy", copied: "copied", copyFailed: "copy failed", discard: "discard" } }); take = ahead.take; return <div ref={surface} tabIndex={0}><canvas onPointerUp={() => ahead.physicalPress("release", 0, 0)} />{ahead.element}</div>; }
  const view = render(<View />);
  const host = view.container.firstElementChild as HTMLElement;
  act(() => { host.focus(); host.querySelector("canvas")!.dispatchEvent(new MouseEvent("pointerup", { bubbles: true, button: 0 })); });
  const field = view.getByRole("textbox");
  expect(document.activeElement).toBe(field);
  fireEvent.input(field, { target: { value: "x" } });
  act(() => vi.advanceTimersByTime(CANVAS_TYPE_AHEAD_MILLISECONDS));
  expect(view.getByRole("alert").textContent).toContain("kept");
  act(() => { view.getByRole("textbox").dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); });
  expect(take()).toBe("");
  vi.useRealTimers();
});
