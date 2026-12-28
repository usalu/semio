import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, within } from "@testing-library/react";
import uniq from "lodash/uniq";
import { RECENT_COLOR_STORAGE_KEY, RecentSwatches, recordRecentColor } from "../🟦️.tsx";
import { ColourPicker } from "../../🟦️.tsx";
import { defaultControlRenderer } from "../../../🌳️Tree/🕹️control-tree/🟦️.tsx";
import cases from "./palette.json";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  localStorage.clear();
});

it.each(["available", "blocked"])("shares a gapless recent row with storage %s", mode => {
  if (mode === "blocked") vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => { throw new DOMException("QuotaExceededError"); });
  const pick = vi.fn();
  const views = ["A", "B"].map(name => render(<RecentSwatches label={name} disabled={name === "B"} onPick={pick} />));
  act(() => cases.picks.forEach(recordRecentColor));
  expect(uniq([...cases.picks].reverse().map(value => value.toLowerCase())).slice(0, 8)).toEqual(cases.recent);
  for (const { container } of views) {
    const group = within(container).getByRole("group");
    expect(group.hasAttribute("data-shared-border-wrap")).toBe(true);
    const buttons = within(group).getAllByRole("button");
    expect(buttons.map(button => button.getAttribute("aria-label")?.split(" ").at(-1))).toEqual(cases.recent);
    expect(buttons.every(button => button.hasAttribute("data-shared-border-cell"))).toBe(true);
    fireEvent.click(buttons[0]!);
  }
  expect(pick.mock.calls).toEqual([[cases.recent[0]]]);
});

it("keeps the palette and model channels joined while the advanced sections fold", async () => {
  const pick = vi.fn();
  const view = render(<ColourPicker id="paint" value="#0080ff" label="Paint" onPick={pick} />);
  fireEvent.click(view.getByRole("button"));
  const dialog = await view.findByRole("dialog");
  const palette = dialog.querySelector("[data-colour-palette]")!;
  expect(palette.hasAttribute("data-shared-border-wrap")).toBe(true);
  expect(palette.querySelectorAll("button").length).toBe(cases.paletteSize);
  expect(dialog.querySelectorAll("details:not([open])").length).toBe(cases.folds);
  for (const [model, count] of Object.entries(cases.models)) {
    fireEvent.change(within(dialog).getByRole("combobox"), { target: { value: model } });
    const fields = within(dialog).getAllByRole("spinbutton");
    expect(fields).toHaveLength(count);
    expect(fields.every(field => field.closest("[data-shared-border-cell]"))).toBe(true);
  }
  fireEvent.click(palette.querySelector("button")!);
  expect(pick).toHaveBeenLastCalledWith("#000000");
});

it("uses the same picker for a named tree colour control", () => {
  const change = vi.fn();
  const view = render(defaultControlRenderer({ controlKind: "color", path: "style/ink", meta: { label: "Ink" }, value: cases.recent[0], onChange: change }));
  fireEvent.click(view.getByRole("button", { name: "Ink " + cases.recent[0] }));
  fireEvent.click(view.getByRole("dialog").querySelector("[data-colour-palette] button")!);
  expect(change.mock.calls).toEqual([["#000000"]]);
});

it("only publishes committed colours to recent choices", () => {
  const view = render(<ColourPicker id="paint" value="#0080ff" label="Paint" onPick={vi.fn()} />);
  const trigger = view.getByRole("button");
  fireEvent.click(trigger);
  fireEvent.keyDown(view.getByRole("dialog"), { key: "Escape" });
  expect(localStorage.getItem(RECENT_COLOR_STORAGE_KEY)).toBeNull();
  fireEvent.click(trigger);
  fireEvent.click(view.getByRole("dialog").querySelector("[data-colour-palette] button")!);
  expect(JSON.parse(localStorage.getItem(RECENT_COLOR_STORAGE_KEY)!)[0]).toBe("#000000");
});
