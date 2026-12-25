/** 🔍️ A text left in an unfocused command line is not what Enter in the viewport means, and Escape empties the line. */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { routeEngagementKey, routeWindowSearchEscape, Search, type SearchSpec } from "../../🟦️.tsx";

const line = (value: string): HTMLInputElement => {
  document.body.innerHTML = `<div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input" /></div><div data-engagement-viewport tabindex="0"></div></div>`;
  const field = document.querySelector("input")!;
  field.value = value;
  return field;
};
const viewport = (): HTMLElement => document.querySelector<HTMLElement>("[data-engagement-viewport]")!;
const spec = () => {
  const taken = { submit: vi.fn(), change: vi.fn(), abort: vi.fn(), confirm: vi.fn() };
  const search: SearchSpec = { sessionActive: true, input: { id: "search-input", value: "", onChange: taken.change, onSubmit: taken.submit, onAbort: taken.abort }, possibles: [{ id: "confirm", label: "Confirm", shortcut: "Enter", onSelect: taken.confirm }] };
  return { search, taken };
};
const press = (key: string, target: EventTarget) => ({ key, target, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, defaultPrevented: false, isComposing: false });

describe("window search line", () => {
  afterEach(() => {
    document.body.innerHTML = "";
  });

  it("confirms the running tool on Enter instead of submitting the text of an unfocused line", () => {
    line("box");
    const { search, taken } = spec();
    routeEngagementKey(search, press("Enter", viewport()));
    expect(taken.confirm).toHaveBeenCalledTimes(1);
    expect(taken.submit).not.toHaveBeenCalled();
  });

  it("submits the text while the line has the focus", () => {
    const field = line("2.5");
    field.focus();
    const { search, taken } = spec();
    routeEngagementKey(search, press("Enter", viewport()));
    expect(taken.submit).toHaveBeenCalledWith("2.5");
  });

  it("lets Enter act on the text as it stands, not on what the list was computed from", () => {
    const chosen: string[] = [];
    const submit = vi.fn();
    const view = render(<Search active input={{ id: "search-input", onSubmit: submit }} possibles={["Surface", "Sphere"].map((label) => ({ id: label.toLowerCase(), label, onSelect: () => chosen.push(label) }))} />);
    const field = view.container.querySelector("input")!;
    fireEvent.change(field, { target: { value: "s" } });
    field.value = "sphere";
    fireEvent.keyDown(field, { key: "Enter" });
    expect(chosen).toEqual(["Sphere"]);
    expect(submit).not.toHaveBeenCalled();
  });

  it("empties the line when Escape ends the tool from outside it", () => {
    line("box");
    const sent: string[] = [];
    document.body.addEventListener("ui-search-line-draft", (event) => sent.push((event as CustomEvent<{ text: string }>).detail.text));
    const { search, taken } = spec();
    expect(routeWindowSearchEscape(search, press("Escape", viewport()), { chromeVisible: true, actionActive: true })).toBe(true);
    expect(sent).toEqual([""]);
    expect(taken.abort).toHaveBeenCalledTimes(1);
  });
});

describe("window search line field", () => {
  afterEach(cleanup);

  it("stays empty after Escape although the program still publishes the old text", () => {
    const onAbort = vi.fn();
    const view = render(<Search active input={{ id: "search-input", value: "zzz", onChange: vi.fn(), onAbort }} />);
    const field = view.container.querySelector("input")!;
    expect(field.value).toBe("zzz");
    fireEvent.keyDown(field, { key: "Escape" });
    expect(field.value).toBe("");
    expect(onAbort).toHaveBeenCalledTimes(1);
  });
});
