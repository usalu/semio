/** 🪟 Verifies the editing and focus contract on a graph pane. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { GraphNoteEditor, GraphSliderOverlays, SelectionAlignChrome } from "../../🖼️dag-overlays/🟦️.tsx";
import fixture from "../🧫️fixtures/overlay-placement.json";

afterEach(cleanup);

it.each(fixture.cases)("keeps a note and its keystrokes inside $w by $h", ({ x, y }) => {
  const close = vi.fn();
  const hostKey = vi.fn();
  const view = render(<div role="application" tabIndex={0} onKeyDown={hostKey}><GraphNoteEditor label="Note" text="a" at={{ x, y }} onClose={close} /></div>);
  const note = view.getByRole("textbox", { name: "Note" });
  expect(note.closest("[data-shared-border-frame]")).toBeTruthy();
  fireEvent.change(note, { target: { value: "edited" } });
  fireEvent.keyDown(note, { key: "Enter", shiftKey: true });
  expect(close).not.toHaveBeenCalled();
  fireEvent.keyDown(note, { key: "Enter" });
  expect(close.mock.calls).toEqual([["edited"]]);
  expect(hostKey).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(view.getByRole("application"));
});

it("keeps all six alignment actions keyboard accessible in one shared frame", () => {
  const align = vi.fn();
  const view = render(<SelectionAlignChrome bounds={{ x: 120, y: 8, width: 10, height: 10 }} onAlign={align} />);
  const buttons = view.container.querySelectorAll("button");
  expect(buttons).toHaveLength(6);
  for (const button of buttons) {
    expect(button.getAttribute("aria-label")).toBeTruthy();
    expect(button.closest("[data-shared-border-frame]")).toBe(buttons[0]!.parentElement);
    fireEvent.click(button);
  }
  expect(align.mock.calls.flat()).toEqual(["left", "center-h", "right", "top", "center-v", "bottom"]);
});

it.each(["Enter", "Escape"])("handles %s in the unscaled numeric editor once", key => {
  const commit = vi.fn();
  const change = vi.fn();
  const { slider } = fixture;
  const stateJson = JSON.stringify({ camera: { x: 0, y: 0, zoom: 8 }, sliders: [{ ...slider, x: 0, y: 0 }] });
  const view = render(<div role="application" tabIndex={0}><GraphSliderOverlays scopeId="graph" stateJson={stateJson} logicalW={156} logicalH={80} editable editRequest={{ widgetId: slider.widgetId, sequence: 1 }} onSliderCommit={commit} onSliderChange={change} /></div>);
  const input = view.getByRole("textbox");
  expect(input.closest("[data-graph-slider-zoom]")).toBeNull();
  expect(input.closest("[data-shared-border-frame]")).toBeTruthy();
  fireEvent.change(input, { target: { value: "3,5" } });
  fireEvent.keyDown(input, { key });
  expect(commit.mock.calls).toEqual(key === "Enter" ? [[slider.widgetId, 3.5]] : []);
  expect(change.mock.calls).toEqual(commit.mock.calls);
  expect(document.activeElement).toBe(view.getByRole("application"));
});
