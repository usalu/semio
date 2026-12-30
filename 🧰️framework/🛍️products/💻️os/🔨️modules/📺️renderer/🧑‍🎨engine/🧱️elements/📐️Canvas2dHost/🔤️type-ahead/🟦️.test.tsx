// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useRef } from "react";
import { canvasTextAheadV1, useCanvasTypeAheadV1 } from "./🟦️.tsx";

afterEach(cleanup);
it("buffers typing after a text-tool press until the editor takes it", () => {
  let take!: () => string;
  function View() { const surface = useRef<HTMLDivElement>(null); const ahead = useCanvasTypeAheadV1({ surface, camera: {}, ahead: true, editing: false, labels: { name: "canvas", kept: "kept", tooLong: "too long", late: "late", retry: "wait", copy: "copy", discard: "discard" } }); take = ahead.take; return <div ref={surface} tabIndex={0}><canvas />{ahead.element}</div>; }
  const view = render(<View />);
  const surface = view.container.firstElementChild as HTMLElement;
  act(() => { surface.focus(); surface.querySelector("canvas")!.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, button: 0 })); for (const key of ["a", "b", "Backspace", "c"]) surface.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })); });
  expect(take()).toBe("ac");
  expect(take()).toBe("");
  expect(canvasTextAheadV1('[{"role":"meta","textAhead":true}]')).toBe(true);
  expect(canvasTextAheadV1("bad")).toBe(false);
});

it("offers retained text after a delay and Escape discards it", () => {
  vi.useFakeTimers();
  let take!: () => string;
  function View() { const surface = useRef<HTMLDivElement>(null); const ahead = useCanvasTypeAheadV1({ surface, camera: {}, ahead: true, editing: false, labels: { name: "canvas", kept: "kept", tooLong: "too long", late: "late", retry: "wait", copy: "copy", discard: "discard" } }); take = ahead.take; return <div ref={surface} tabIndex={0}><canvas />{ahead.element}</div>; }
  const view = render(<View />);
  const host = view.container.firstElementChild as HTMLElement;
  act(() => { host.focus(); host.querySelector("canvas")!.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, button: 0 })); host.dispatchEvent(new KeyboardEvent("keydown", { key: "x", bubbles: true, cancelable: true })); vi.advanceTimersByTime(2000); });
  expect(view.getByRole("status").textContent).toContain("kept");
  act(() => { view.getByRole("textbox").dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); });
  expect(take()).toBe("");
  vi.useRealTimers();
});
