// @vitest-environment jsdom
/** 🔀️ Repeated layer toggles must not derive both presses from a stale publication. */
import userEvent from "@testing-library/user-event";
import { act, cleanup, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../🧱️node-tree/🟦️.tsx";
import fixture from "./🔣️.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useLabel: (key: string) => key }));
afterEach(cleanup);

for (const appearance of fixture.presentations) for (const input of fixture.inputs) it(`retains rapid ${input} ${appearance} presses while publication is delayed`, async () => {
  const user = userEvent.setup();
  const store = new UiDocumentStore("toggle-publication-law");
  const node = { id: 0, key: "raster-inspector.visible.input", component: { type: "toggle", on: fixture.initial, appearance }, accessibility: { label: fixture.label, description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "change", action: "patchLayers", args: { layerId: "p", field: "visible" }, capability: null }], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, menu: null, children: [] } as any;
  store.loadSnapshot({ surface: "toggle-publication-law", revision: 0, root: 0, nodes: [node], layoutEpoch: 0n });
  const inputs: unknown[] = [];
  const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: intent => { inputs.push(intent.input); } }} />);
  const button = view.getByRole(appearance === "checkbox" ? "checkbox" : "button", { name: fixture.label });
  const pressed = () => appearance === "checkbox" ? (button as HTMLInputElement).checked : button.getAttribute("aria-pressed") === "true";
  if (input === "keyboard") { button.focus(); await user.keyboard("[Space][Space]"); }
  else { await user.click(button); await user.click(button); }
  expect(inputs).toEqual([fixture.expected[0]]);
  expect(pressed()).toBe(true);
  await act(async () => { store.loadSnapshot({ surface: "toggle-publication-law", revision: 1, root: 0, nodes: [{ ...node, component: { ...node.component, on: false } }], layoutEpoch: 0n }); });
  await waitFor(() => expect(inputs).toEqual(fixture.expected));
  expect(pressed()).toBe(true);
  await act(async () => { store.loadSnapshot({ surface: "toggle-publication-law", revision: 2, root: 0, nodes: [{ ...node, component: { ...node.component, on: true } }], layoutEpoch: 0n }); });
  expect(pressed()).toBe(true);
});


for (const appearance of ["checkbox", "button"]) it(`recovers a refused ${appearance} without sending its queued press`, async () => {
  const user = userEvent.setup();
  const store = new UiDocumentStore(`toggle-refused-${appearance}`);
  const node = { id: 0, key: "visible", component: { type: "toggle", on: true, appearance }, accessibility: { label: fixture.label, description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "change", action: "patchLayers", args: { layerId: "p", field: "visible" }, capability: null }], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, menu: null, children: [] } as any;
  store.loadSnapshot({ surface: `toggle-refused-${appearance}`, revision: 0, root: 0, nodes: [node], layoutEpoch: 0n });
  let refuse!: (value: any) => void;
  const pending = new Promise<any>(resolve => { refuse = resolve; });
  const inputs: unknown[] = [];
  const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: intent => { inputs.push(intent.input); return pending; } }} />);
  const control = view.getByRole(appearance === "checkbox" ? "checkbox" : "button", { name: fixture.label });
  await user.click(control); await user.click(control);
  expect(inputs).toEqual([false]);
  await act(async () => { refuse({ kind: "refused", inputSeq: 1, reason: "mutation-rejected", retryable: false }); await pending; });
  await waitFor(() => expect(view.getByRole("alert").textContent).toBe("ui.host.inputDraftConflict"));
  expect(inputs).toEqual([false]);
  await user.click(view.getByRole("button", { name: "ui.host.inputDraftDiscard" }));
  expect(view.container.querySelector("[role=alert]")).toBeNull();
  if (appearance === "checkbox") expect((control as HTMLInputElement).checked).toBe(true);
  else expect(control.getAttribute("aria-pressed")).toBe("true");
});

it("does not carry a pending toggle to a different layer", async () => {
  const user = userEvent.setup();
  const store = new UiDocumentStore("toggle-target-law");
  const node = (layer: string, on: boolean) => ({ id: 0, key: "visible", component: { type: "toggle", on }, accessibility: { label: fixture.label, description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "change", action: "patchLayers", args: { layerId: layer, field: "visible" }, capability: null }], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, menu: null, children: [] }) as any;
  store.loadSnapshot({ surface: "toggle-target-law", revision: 0, root: 0, nodes: [node("a", true)], layoutEpoch: 0n });
  let settle!: (value: any) => void;
  const pending = new Promise<any>(resolve => { settle = resolve; });
  const inputs: unknown[] = [];
  const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: intent => { inputs.push(intent.input); return inputs.length === 1 ? pending : undefined; } }} />);
  const original = view.getByRole("button", { name: fixture.label });
  await user.click(original); await user.click(original);
  expect(inputs).toEqual([false]);
  await act(async () => { store.loadSnapshot({ surface: "toggle-target-law", revision: 1, root: 0, nodes: [node("b", true)], layoutEpoch: 0n }); });
  expect(view.getByRole("button", { name: fixture.label }).getAttribute("aria-pressed")).toBe("true");
  vi.useFakeTimers();
  try { await act(async () => { settle({ kind: "applied", inputSeq: 1 }); await pending; await vi.advanceTimersByTimeAsync(3000); }); }
  finally { vi.useRealTimers(); }
  expect(inputs).toEqual([false]);
  await user.click(view.getByRole("button", { name: fixture.label }));
  expect(inputs).toEqual([false, false]);
});
