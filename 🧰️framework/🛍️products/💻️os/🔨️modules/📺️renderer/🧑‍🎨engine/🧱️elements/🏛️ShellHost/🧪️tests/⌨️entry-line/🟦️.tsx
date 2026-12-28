/** ⌨️ Precise drawing from the entry line: a length, Tab, an angle, Tab, a height, Enter, with the real search field, the real key table and the shell's step memory; the field empties on each step and keeps the focus. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { Search, SEARCH_LINE_RELEASE_EVENT_V1 } from "@semio-tech/ui-react";
import { afterEach, expect, it } from "vitest";
import { createEntryStepsV1, cycleWindowV1, entryWindowV1, windowGestureRunningV1, registerGestureProbeV1, resolveGestureKeyV1 } from "../../⌨️gesture-keys/🟦️.ts";

afterEach(cleanup);

it("sends each typed value in order and keeps the field focused", () => {
  const sent: string[] = [];
  const steps = createEntryStepsV1();
  const shell = {};
  const remove = registerGestureProbeV1("plan", () => ({ running: true, cycle: true }), shell);
  const { container } = render(
    <div data-slot="window-body">
      <div data-drawing-surface="" data-window-instance-id="plan" />
      <Search input={{ id: "plan.entry", onChange: (value) => sent.push(`input:${value}`), onSubmit: (value) => sent.push(`submit:${value}`) }} />
    </div>,
  );
  const field = container.querySelector("input")!;
  const onKey = (event: KeyboardEvent) => {
    const windowId = entryWindowV1(event.target);
    if (windowId === null || event.key !== "Tab") return;
    const decision = resolveGestureKeyV1({ key: event.key, modified: event.shiftKey, running: windowGestureRunningV1(windowId, shell), utility: "wall", editable: true, entry: true, bound: event.shiftKey ? null : "gestureNext", declaresEscape: true, declaresBack: true, surface: false, cycle: cycleWindowV1(windowId, shell), previous: steps.previous(windowId) });
    if (decision.kind !== "dispatch") return void sent.push("leaves");
    event.preventDefault();
    sent.push(decision.actionId);
    steps.step(windowId, event.shiftKey ? -1 : 1);
    event.target!.dispatchEvent(new CustomEvent(SEARCH_LINE_RELEASE_EVENT_V1, { bubbles: true }));
  };
  window.addEventListener("keydown", onKey);
  act(() => field.focus());
  for (const value of ["3.5", "45"]) {
    fireEvent.change(field, { target: { value } });
    fireEvent.keyDown(field, { key: "Tab" });
    expect([field.value, document.activeElement === field]).toEqual(["", true]);
  }
  fireEvent.change(field, { target: { value: "2.8" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(sent).toEqual(["input:3.5", "gestureNext", "input:45", "gestureNext", "input:2.8", "submit:2.8"]);
  sent.length = 0;
  for (let press = 0; press < 3; press++) fireEvent.keyDown(field, { key: "Tab", shiftKey: true });
  expect(sent).toEqual(["gesturePrevious", "gesturePrevious", "leaves"]);
  window.removeEventListener("keydown", onKey);
  remove();
});
