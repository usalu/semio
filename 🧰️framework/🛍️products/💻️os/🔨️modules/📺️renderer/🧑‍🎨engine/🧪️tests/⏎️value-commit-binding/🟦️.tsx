/** ⏎️ A value the user enters is dispatched once on Enter or blur, dropped on Escape, and refused in the user's language when no action can take it. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react";
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { UiDocumentStore } from "../../🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { InterpretedUiNode } from "../../🧱️elements/🗣️Interpreter/🟦️.tsx";
import law from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/value-commit-binding.json";

const instances: ReturnType<typeof createShellI18nInstance>[] = [];

afterEach(() => {
  cleanup();
  for (const instance of instances.splice(0)) disposeShellI18nInstance(instance);
  vi.restoreAllMocks();
});

const bound = (trigger: string) => ({ trigger, action: { scope: "app", name: `on-${trigger}`, version: 1 }, args: { field: "name" } });

function mount(component: object, triggers: readonly string[], locale: "en" | "de" = "en") {
  const refusals = vi.spyOn(console, "error").mockImplementation(() => {});
  const store = new UiDocumentStore("value-commit");
  store.loadSnapshot({ surface: "value-commit", revision: 1, root: 1, layoutEpoch: 0n, nodes: [{
    id: 1, key: "name", component, disabled: false, children: [], layout: { kind: "leaf", width: "hug", height: "hug" }, style: {}, accessibility: { label: "Name" }, bindings: triggers.map(bound),
  }] } as any);
  const intents: any[] = [];
  const instance = createShellI18nInstance(locale);
  instances.push(instance);
  const view = render(createElement(UiI18nProvider, { instance }, createElement(InterpretedUiNode, { store, onAction: () => {}, onIntent: intent => { intents.push(intent); } })));
  const refused = () => refusals.mock.calls.some(call => String(call[0]).includes("edit refused"));
  return { view, intents, refused };
}

async function enter(input: HTMLInputElement, value: string, gesture: string): Promise<void> {
  await act(async () => {
    fireEvent.focus(input);
    fireEvent.change(input, { target: { value } });
    if (gesture === "blur") fireEvent.blur(input);
    else fireEvent.keyDown(input, { key: gesture === "enter" ? "Enter" : "Escape" });
  });
}

const draftField = { type: "input", kind: "text", value: "Name", commit: "blur" };

for (const row of law.gestures) it(row.name, async () => {
  const { view, intents, refused } = mount(draftField, [row.trigger]);
  const input = view.getByRole("textbox", { name: "Name" }) as HTMLInputElement;
  await enter(input, "Renamed", row.gesture);
  expect(intents.map(intent => intent.input)).toEqual(row.dispatched);
  expect(input.value).toBe(row.shown);
  expect(input.getAttribute("aria-invalid") === "true").toBe(row.refused);
  expect(refused()).toBe(row.refused);
});

it("dispatches a field bound to both value triggers once, through commit", async () => {
  const { view, intents } = mount(draftField, ["change", "commit"]);
  const input = view.getByRole("textbox", { name: "Name" }) as HTMLInputElement;
  await enter(input, "Renamed", "enter");
  await act(async () => { fireEvent.blur(input); });
  expect(intents.map(intent => [intent.action.name, intent.input])).toEqual([["on-commit", "Renamed"]]);
});

it("keeps a field without a draft firing on every change", async () => {
  const { view, intents } = mount({ type: "input", kind: "text", value: "Name" }, ["change"]);
  const input = view.getByRole("textbox", { name: "Name" }) as HTMLInputElement;
  await act(async () => { fireEvent.change(input, { target: { value: "A" } }); });
  await act(async () => { fireEvent.change(input, { target: { value: "AB" } }); });
  expect(intents.map(intent => intent.input)).toEqual(["A", "AB"]);
});

it("keeps a number stepper bound to change firing on every step", async () => {
  const { view, intents, refused } = mount({ type: "numberStepper", value: 1, step: 1, uniform: true }, ["change"]);
  const increment = [...view.container.querySelectorAll("button")].at(-1)!;
  for (let step = 0; step < 3; step++) await act(async () => {
    fireEvent.pointerDown(increment, { button: 0 });
    fireEvent.pointerUp(increment, { button: 0 });
    fireEvent.click(increment);
  });
  const steps = intents.filter(intent => intent.input !== null && intent.input !== undefined);
  expect(steps.length).toBeGreaterThanOrEqual(3);
  expect(steps.every(intent => intent.action.name === "on-change")).toBe(true);
  expect(refused()).toBe(false);
});

for (const locale of ["en", "de"] as const) {
  it(`announces a refused draft in ${locale}`, async () => {
    const { view } = mount(draftField, ["change"], locale);
    await enter(view.getByRole("textbox", { name: "Name" }) as HTMLInputElement, "Renamed", "enter");
    expect(view.getByRole("alert").textContent).toBe(law.refusal.draft[locale]);
  });
  it(`announces a refused choice in ${locale}`, async () => {
    const { view, intents } = mount({ type: "select", appearance: "segmented", value: "a", items: [{ value: "a", label: "A" }, { value: "b", label: "B" }] }, ["commit"], locale);
    await act(async () => { fireEvent.click(view.getByRole("radio", { name: "B" })); });
    expect(intents).toEqual([]);
    expect(view.getByRole("alert").textContent).toBe(law.refusal.choice[locale]);
  });
}
