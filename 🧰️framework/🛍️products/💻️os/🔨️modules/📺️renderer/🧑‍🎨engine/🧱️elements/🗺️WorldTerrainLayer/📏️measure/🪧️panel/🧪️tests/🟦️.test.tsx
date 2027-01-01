// @vitest-environment jsdom
import { afterAll, expect, test } from "vitest";
import { JSDOM } from "jsdom";
import layout from "./layout.json" with { type: "json" };
import fixture from "../../🧪️tests/🔣️.json" with { type: "json" };
import type { TerrainMeasurePoint } from "../../🟦️.ts";
import { createTerrainMeasureStore } from "../../🗂️store/🟦️.ts";
import { writeSystemClipboardText } from "../../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";

const dom = new JSDOM("<!doctype html><body></body>");
const names = ["window", "document", "navigator", "Node", "Element", "HTMLElement", "MutationObserver", "getComputedStyle", "KeyboardEvent", "IS_REACT_ACT_ENVIRONMENT"] as const;
const previous = names.map((name) => [name, Object.getOwnPropertyDescriptor(globalThis, name)] as const);
for (const name of names) Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === "IS_REACT_ACT_ENVIRONMENT" ? true : name === "window" ? dom.window : (dom.window as unknown as Record<string, unknown>)[name] });

const { act, cleanup, fireEvent, render, within } = await import("@testing-library/react");
const { WorldTerrainMeasurePanel } = await import("../🟦️.tsx");

afterAll(() => {
  cleanup();
  for (const [name, descriptor] of previous) if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name);
});

const terrainJson = JSON.stringify({ elevationGrid: fixture.grid });
const line = fixture.lines[1]!;

test("readout, values, profile alternative and clearing in both languages", () => {
  for (const locale of ["en", "de"] as const) {
    const words = fixture.panel[locale];
    const store = createTerrainMeasureStore();
    const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale={locale} />);
    const queries = within(view.container);
    act(() => store.pick(line.from as unknown as TerrainMeasurePoint));
    expect(queries.getByText(words.point)).toBeTruthy();
    expect(queries.getByText(words.prompt)).toBeTruthy();
    act(() => store.pick(line.to as unknown as TerrainMeasurePoint));
    expect(queries.getByText(words.distance)).toBeTruthy();
    expect(queries.getByText(words.difference)).toBeTruthy();
    expect(queries.getByRole("img").querySelector("desc")!.textContent).toContain("180");
    expect(queries.getByText(words.more)).toBeTruthy();
    fireEvent.keyDown(window, { key: "Enter" });
    expect(queries.getByText(words.done)).toBeTruthy();
    const order = [view.container.querySelector("dl")!, view.container.querySelector("figure")!, view.container.querySelector("form")!];
    order.slice(1).forEach((next, at) => expect(order[at]!.compareDocumentPosition(next) & dom.window.Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy());
    expect(view.container.querySelector("form")!.closest("details")!.open).toBe(false);
    expect(view.container.querySelectorAll("tbody tr").length).toBe(11);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(store.get().points).toEqual([]);
    act(() => store.pick(line.from as unknown as TerrainMeasurePoint));
    fireEvent.click(queries.getByRole("button", { name: words.clear }));
    expect(store.get().points).toEqual([]);
    view.unmount();
  }
});

test("points are added, undone, closed to an outline and copied in both languages", async () => {
  for (const locale of ["en", "de"] as const) {
    const words = fixture.panel[locale];
    const store = createTerrainMeasureStore();
    const copied: string[] = [];
    let refuse = false;
    const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale={locale} copy={async (text) => { if (refuse) throw new Error("denied"); copied.push(text); }} />);
    const queries = within(view.container);
    for (const at of [[5.5, 50.5], [5.52, 50.5], [5.52, 50.52]]) act(() => store.pick(at as unknown as TerrainMeasurePoint));
    fireEvent.click(queries.getByRole("button", { name: words.undo }));
    expect(store.get().points).toHaveLength(2);
    act(() => store.pick([5.52, 50.52]));
    fireEvent.keyDown(window, { key: "Backspace" });
    expect(store.get().points).toHaveLength(2);
    act(() => store.pick([5.52, 50.52]));
    fireEvent.click(queries.getByRole("checkbox", { name: words.closed }));
    expect(queries.getByText(words.cut)).toBeTruthy();
    await act(async () => void fireEvent.click(queries.getByRole("button", { name: words.copy })));
    expect(queries.getByText(words.copied)).toBeTruthy();
    expect(copied[0]!.split("\r\n").slice(1, 5).map((line) => line.split(",")[0])).toEqual(["A", "B", "C", "A"]);
    refuse = true;
    await act(async () => void fireEvent.click(queries.getByRole("button", { name: words.copy })));
    expect(queries.getByText(words.copyFailed)).toBeTruthy();
    view.unmount();
  }
});

test("typed coordinates measure without a pointer and refuse nonsense", () => {
  const store = createTerrainMeasureStore();
  const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale="en" />);
  const queries = within(view.container);
  fireEvent.click(view.container.querySelector("form")!.closest("details")!.querySelector("summary")!);
  const add = () => fireEvent.click(queries.getByRole("button", { name: "Add point" }));
  add();
  expect(queries.getByRole("alert").textContent).not.toBe("");
  for (const longitude of ["5.5", "5.52"]) {
    fireEvent.change(queries.getByLabelText("Latitude"), { target: { value: "50,51" } });
    fireEvent.change(queries.getByLabelText("Longitude"), { target: { value: longitude } });
    add();
  }
  expect(store.get().points).toEqual([[5.5, 50.51], [5.52, 50.51]]);
  expect(view.container.querySelectorAll("dl > [data-shared-border-cell]")).toHaveLength(layout.coveredRows);
  expect(queries.getByRole("alert").textContent).toBe("");
  view.unmount();
  expect(store.get().points).toEqual([]);
});

test("streamed terrain says why it cannot be measured", () => {
  const view = render(<WorldTerrainMeasurePanel terrainJson={JSON.stringify({ tileUrlTemplate: "x" })} store={createTerrainMeasureStore()} locale="de" />);
  expect(view.container.textContent).toBe("Zum Messen wird ein Gelände mit Höhenraster benötigt. Ein Raster erstellen oder importieren.");
  view.unmount();
});

test("a finger reads the profile by tapping and the value stays after lifting", () => {
  const store = createTerrainMeasureStore();
  const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale="en" />);
  act(() => store.set([line.from, line.to] as unknown as TerrainMeasurePoint[]));
  const profile = within(view.container).getByRole("img");
  profile.getBoundingClientRect = () => ({ left: 0, width: 200 }) as DOMRect;
  const readout = () => view.container.querySelector("figure span[aria-hidden]")!.textContent;
  const before = readout();
  fireEvent(profile, new dom.window.MouseEvent("pointerdown", { bubbles: true, clientX: 100 }));
  const tapped = readout();
  expect(tapped).not.toBe(before);
  const lift = new dom.window.MouseEvent("pointerout", { bubbles: true });
  Object.defineProperty(lift, "pointerType", { value: "touch" });
  fireEvent(profile, lift);
  expect(readout()).toBe(tapped);
  view.unmount();
});

test("the framed panel keeps its fields adjacent and Escape clears only the addressed window", () => {
  for (const row of layout.escape) {
    const stores = { left: createTerrainMeasureStore(), right: createTerrainMeasureStore() };
    const view = render(<>{(["left", "right"] as const).map(id => (
      <div key={id} id={id} data-slot="window" data-active={id === row.active}>
        <WorldTerrainMeasurePanel terrainJson={terrainJson} store={stores[id]} locale="de" />
      </div>
    ))}</>);
    const panel = view.container.querySelector('[data-slot="terrain-measure"]')!;
    expect(panel.hasAttribute("data-shared-border-frame")).toBe(true);
    const body = panel.querySelector('[data-slot="terrain-measure-body"]')!;
    expect(body.classList.contains(layout.scroll) && body.classList.contains(layout.overscroll)).toBe(true);
    expect(body.querySelectorAll("form [data-shared-border-cell] input")).toHaveLength(layout.coordinateFields);
    expect(body.querySelector("form")!.closest("details")!.open).toBe(!layout.collapsed);
    act(() => Object.values(stores).forEach(store => store.pick(line.from as unknown as TerrainMeasurePoint)));
    fireEvent.keyDown(row.origin ? view.container.querySelector(`#${row.origin} input`)! : window, { key: "Escape" });
    for (const [id, store] of Object.entries(stores)) expect(store.get().points.length > 0).toBe(id === row.retained);
    view.unmount();
  }
});

test("a removed measure cannot publish a queued CSV", async () => {
  const started = Promise.withResolvers<void>();
  const finish = Promise.withResolvers<void>();
  const heldText = fixture.panel.en.done;
  const writes: string[] = [];
  const clipboard = Object.getOwnPropertyDescriptor(navigator, "clipboard");
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async (text: string) => {
    writes.push(text);
    if (text === heldText) { started.resolve(); await finish.promise; }
  } } });
  const store = createTerrainMeasureStore();
  const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale="en" />);
  const held = writeSystemClipboardText({ dslText: heldText });
  try {
    await started.promise;
    act(() => { store.pick(line.from as unknown as TerrainMeasurePoint); store.pick(line.to as unknown as TerrainMeasurePoint); });
    fireEvent.click(within(view.container).getByRole("button", { name: fixture.panel.en.copy }));
    view.unmount();
    finish.resolve();
    await held;
    await writeSystemClipboardText({ dslText: fixture.panel.en.clear });
    expect(writes).toEqual([heldText, fixture.panel.en.clear]);
  } finally {
    view.unmount();
    finish.resolve();
    await held;
    if (clipboard) Object.defineProperty(navigator, "clipboard", clipboard);
    else Reflect.deleteProperty(navigator, "clipboard");
  }
});
