import { createElement } from "react";
import { fireEvent, render, cleanup } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import cases from "./graph-editor-escape-cases.json";
import { GraphNoteEditor, GraphSliderOverlays } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🖼️dag-overlays/🟦️.tsx";

afterEach(cleanup);
for (const row of cases) {
  it(`note ${row.event}`, () => {
    const close = vi.fn(), graphKey = vi.fn();
    const view = render(createElement("div", { role: "application", tabIndex: 0, onKeyDown: graphKey },
      createElement(GraphNoteEditor, { label: "Note", text: "before", at: { x: 0, y: 0 }, onClose: close })));
    const app = view.getByRole("application");
    const input = view.getByRole("textbox", { name: "Note" });
    input.focus();
    fireEvent.change(input, { target: { value: "after" } });
    if (row.event === "blur") fireEvent.blur(input);
    else expect(fireEvent.keyDown(input, { key: row.event, isComposing: row.composing })).toBe(row.composing);
    expect(close).toHaveBeenCalledTimes(row.composing ? 0 : 1);
    if (!row.composing) expect(close).toHaveBeenCalledWith(row.commit ? "after" : null);
    expect(graphKey).not.toHaveBeenCalled();
    if (row.focus) expect(document.activeElement).toBe(app);
    if (row.composing) expect(document.activeElement).toBe(input);
  });
  it(`slider ${row.event}`, () => {
    const change = vi.fn(), commit = vi.fn(), graphKey = vi.fn();
    const slider = { widgetId: "n", label: "Value", value: 1, min: 0, max: 10, step: 1, x: 0, y: 0, w: 100, h: 10 };
    const view = render(createElement("div", { role: "application", tabIndex: 0, onKeyDown: graphKey },
      createElement(GraphSliderOverlays, { scopeId: "scope", stateJson: JSON.stringify({ sliders: [slider] }), logicalW: 400, logicalH: 400, editable: true, onSliderChange: change, onSliderCommit: commit, editRequest: { widgetId: "n", sequence: 1 } })));
    const app = view.getByRole("application");
    const input = view.getByRole("textbox");
    input.focus();
    fireEvent.change(input, { target: { value: "5" } });
    if (row.event === "blur") fireEvent.blur(input);
    else expect(fireEvent.keyDown(input, { key: row.event, isComposing: row.composing })).toBe(row.composing);
    expect(change).toHaveBeenCalledTimes(row.commit ? 1 : 0);
    expect(commit).toHaveBeenCalledTimes(row.commit ? 1 : 0);
    if (row.commit) expect(commit).toHaveBeenCalledWith("n", 5);
    expect(graphKey).not.toHaveBeenCalled();
    if (row.focus) expect(document.activeElement).toBe(app);
    if (row.composing) expect(document.activeElement).toBe(input);
  });
}
