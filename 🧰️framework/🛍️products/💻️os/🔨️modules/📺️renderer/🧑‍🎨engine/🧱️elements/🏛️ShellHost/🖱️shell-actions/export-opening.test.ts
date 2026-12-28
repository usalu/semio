import { expect, it, vi } from "vitest";
import { createElement } from "react";
import { fireEvent, render } from "@testing-library/react";
import { isReadOnlyTransferExportV1, waitForExportOpeningV1 } from "./export-opening.ts";
import cases from "./export-opening.json" with { type: "json" };

it.each([["exportPng", true], ["exportJpeg", true], ["importImage", false]] as const)("classifies declared transfer command %s", (id, expected) => {
  expect(isReadOnlyTransferExportV1(id, { kind: "shell", category: "transfer", semantics: { effects: { external: false } } })).toBe(expected);
});

it.each(cases)("preserves export ownership: $name", async ({ states, expected, exports }) => {
  let step = 0, calls = 0;
  const state = () => states[Math.min(step, states.length - 1)]!;
  const result = await waitForExportOpeningV1({ current: () => state().current, opening: () => state().opening, now: () => step * 50, deadline: 100, pause: async () => { step++; } });
  if (result === "ready") calls++;
  expect(result).toBe(expected);
  expect(calls).toBe(exports);
});

it.each([true, false])("a mounted export waits for persistence and respects its captured owner (current=%s)", async stillCurrent => {
  let opening = true, current = true, wake: (() => void) | undefined;
  let done: () => void = () => {};
  const finished = new Promise<void>(resolve => { done = resolve; });
  const exported = vi.fn();
  const run = async () => {
    const result = await waitForExportOpeningV1({ current: () => current, opening: () => opening, now: () => 0, deadline: 100, pause: () => new Promise(resolve => { wake = resolve; }) });
    if (result === "ready") exported();
    done();
  };
  const view = render(createElement("button", { onClick: () => void run() }, "Export"));
  fireEvent.click(view.getByRole("button", { name: "Export" }));
  expect(exported).not.toHaveBeenCalled();
  current = stillCurrent;
  opening = false;
  wake?.();
  await finished;
  expect(exported).toHaveBeenCalledTimes(stillCurrent ? 1 : 0);
  view.unmount();
});
