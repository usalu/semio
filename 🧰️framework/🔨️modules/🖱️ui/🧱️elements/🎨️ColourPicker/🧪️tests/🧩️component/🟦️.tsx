import * as React from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { ColourPicker } from "../../🟦️.tsx";
import cases from "./gesture.json";

afterEach(cleanup);

it.each(cases)("ends the colour preview exactly once on $end", ({ end, reason, commits }) => {
  const onCancel = vi.fn(), onPick = vi.fn(), onPreview = vi.fn();
  const view = render(<ColourPicker id="paint" value="#ff0000" label="Paint" invalid onCancel={onCancel} onPick={onPick} onPreview={onPreview} />);
  const trigger = view.getByRole("button");
  expect(trigger.getAttribute("aria-invalid")).toBe("true");
  fireEvent.click(trigger);
  const area = view.getAllByRole("slider")[0]!;
  area.setPointerCapture = vi.fn();
  area.getBoundingClientRect = () => new DOMRect(0, 0, 100, 100);
  const pointer = { pointerId: 7, clientX: 50, clientY: 50 };
  fireEvent.pointerDown(area, pointer);
  expect(onPreview).toHaveBeenCalledOnce();
  const finish = { pointerCancel: fireEvent.pointerCancel, lostPointerCapture: fireEvent.lostPointerCapture, blur: fireEvent.blur, pointerUp: fireEvent.pointerUp };
  finish[end as keyof typeof finish](area, pointer);
  fireEvent.lostPointerCapture(area, pointer);
  fireEvent.pointerUp(area, pointer);
  expect(onCancel.mock.calls).toEqual(reason ? [[reason]] : []);
  expect(onPick).toHaveBeenCalledTimes(commits);
  if (reason) expect(trigger.textContent?.toLowerCase()).toBe("#ff0000");
});
