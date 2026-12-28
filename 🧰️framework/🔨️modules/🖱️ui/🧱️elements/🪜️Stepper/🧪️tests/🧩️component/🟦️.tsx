// #region 🔌️Adapters
import * as React from "react";
import presses from "./presses.json";
import { act, fireEvent, render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import numberControlsFixture from "@semio-tech/ui-contract/testing/fixtures/number-controls.json";
import empty from "./empty.json";
import { Stepper } from "../../🟦️.tsx";
// #endregion 🔌️Adapters

// #region 🪜️StepperMatrix
describe("Stepper", () => {
  it.each(presses)("publishes each step once for $name", ({ start, kind, values }) => {
    vi.useFakeTimers();
    const change = vi.fn(), release = vi.fn();
    const view = render(<Stepper id="amount" aria-label="Amount" value={start} max={5} onChange={change} onPointerUp={release} />);
    try {
      const plus = view.container.querySelector('[data-slot="stepper-plus"]')!;
      if (kind === "click") fireEvent.click(plus, { detail: 0 });
      else {
        fireEvent.pointerDown(plus, { pointerId: 7, button: 0 });
        if (kind === "hold") act(() => { vi.advanceTimersByTime(710); });
        fireEvent.pointerUp(plus, { pointerId: 7 });
        fireEvent.click(plus, { detail: 1 });
        act(() => { vi.advanceTimersByTime(800); });
      }
      expect(change.mock.calls.flat()).toEqual(values);
      expect(release).toHaveBeenCalledOnce();
    } finally {
      view.unmount();
      vi.useRealTimers();
    }
  });
  it("reports an explicit clear only when requested", () => {
    const clear = vi.fn(), change = vi.fn();
    const { getByRole } = render(<Stepper id="position" aria-label="Position" value={1} onChange={change} onClear={clear} />);
    fireEvent.change(getByRole("spinbutton"), { target: { value: "" } });
    expect(clear).toHaveBeenCalledOnce(); expect(change).not.toHaveBeenCalled();
  });
  it("keeps an unstaged required value empty until input or a key stages it", () => {
    const change = vi.fn();
    const { getByRole, rerender, container } = render(<Stepper id="position" aria-label="Position" empty required min={empty.minimum} defaultValue={empty.minimum} onChange={change} />);
    const field = getByRole("spinbutton") as HTMLInputElement;
    expect([field.value, field.placeholder, field.required]).toEqual([empty.initial, empty.placeholder, true]);
    fireEvent.focus(field); fireEvent.blur(field);
    expect(field.value).toBe(empty.initial); expect(change).not.toHaveBeenCalled();
    fireEvent.keyDown(field, { key: "Home" }); expect(change).toHaveBeenLastCalledWith(empty.staged); change.mockClear();
    const plus = container.querySelector('[data-slot="stepper-plus"]')!;
    fireEvent.pointerDown(plus); fireEvent.pointerUp(plus); expect(change).toHaveBeenLastCalledWith(empty.minimum + 1); change.mockClear();
    fireEvent.focus(field); fireEvent.change(field, { target: { value: empty.typed } });
    expect(change).toHaveBeenLastCalledWith(empty.staged);
    fireEvent.blur(field);
    rerender(<Stepper id="position" aria-label="Position" value={empty.existing} min={empty.minimum} onChange={change} />);
    expect(field.value).toBe(String(empty.existing));
  });
  it("answers every shared keyboard-law row of an unbounded or bounded field through the arrow, page, Home and End keys", () => {
    const physical = { increment: "ArrowUp", decrement: "ArrowDown", pageUp: "PageUp", pageDown: "PageDown", home: "Home", end: "End" } as const;
    expect(new Set(numberControlsFixture.keys.map((row) => row.key))).toEqual(new Set(Object.keys(physical)));
    for (const row of numberControlsFixture.keys) {
      const precision = "precision" in row ? row.precision : null;
      const factor = "factor" in row ? row.factor : null;
      const change = vi.fn();
      const { getByRole, unmount } = render(<Stepper id={`stepper.${row.case}`} aria-label={row.case} value={row.current} min={row.min ?? undefined} max={row.max ?? undefined} step={row.step} precision={precision ?? undefined} displayFactor={factor} snapValues={row.snaps} onChange={change} />);
      const caret = (row.key === "home" && row.min === null) || (row.key === "end" && row.max === null);
      const pressed = fireEvent.keyDown(getByRole("spinbutton"), { key: physical[row.key as keyof typeof physical], shiftKey: row.large });
      if (caret) expect([pressed, change.mock.calls.length, row.expected], `${row.case}: the caret keeps a Home/End without its bound`).toEqual([true, 0, row.current]);
      else expect(change, row.case).toHaveBeenLastCalledWith(row.expected);
      unmount();
    }
  });

  it("shows a radian value in degrees with its unit and reads a typed 90 back as π/2 exactly", () => {
    const change = vi.fn();
    const { getByRole, container } = render(<Stepper id="stepper.heading" aria-label="Heading" value={Math.PI / 4} step={Math.PI / 180} displayFactor={180 / Math.PI} unit="°" snapValues={[0, Math.PI / 2]} aria-valuetext="45 °" onChange={change} />);
    const field = getByRole("spinbutton") as HTMLInputElement;
    expect(field.value).toBe("45");
    expect(field.getAttribute("aria-valuetext")).toBe("45 °");
    expect(container.querySelector('[data-slot="stepper-unit"]')!.textContent).toBe("°");
    fireEvent.focus(field);
    fireEvent.change(field, { target: { value: "90" } });
    expect(change).toHaveBeenLastCalledWith(Math.PI / 2);
  });

  it("refuses a typed value beyond a hard bound visibly, keeping the draft and dispatching nothing", () => {
    const change = vi.fn();
    const { getByRole, queryByRole } = render(<Stepper id="stepper.gap" aria-label="Gap" value={2} step={1} precision={1} unit="mm" snapValues={[0, 5, 10]} limits={{ max: { value: 10, refusal: "Must be at most 10 mm" } }} onChange={change} />);
    const field = getByRole("spinbutton") as HTMLInputElement;
    fireEvent.focus(field);
    fireEvent.change(field, { target: { value: "12" } });
    expect(getByRole("alert").textContent).toBe("Must be at most 10 mm");
    expect(field.getAttribute("aria-invalid")).toBe("true");
    expect(field.getAttribute("aria-describedby")).toBe("stepper-gap-refusal");
    expect(field.value).toBe("12");
    expect(change).not.toHaveBeenCalled();
    fireEvent.change(field, { target: { value: "7" } });
    expect(queryByRole("alert")).toBeNull();
    expect(change).toHaveBeenLastCalledWith(7);
    fireEvent.keyDown(field, { key: "PageUp" });
    expect(change).toHaveBeenLastCalledWith(10);
  });
});
// #endregion 🪜️StepperMatrix
