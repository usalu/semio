// @vitest-environment jsdom
import { afterAll, expect, test } from "vitest";
import { JSDOM } from "jsdom";
import fixture from "../../🧪️tests/🔣️.json" with { type: "json" };
import { createTerrainMeasureStore, type TerrainMeasurePoint } from "../../🟦️.ts";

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
    const order = [view.container.querySelector("dl")!, view.container.querySelector("figure")!, view.container.querySelector("form")!];
    order.slice(1).forEach((next, at) => expect(order[at]!.compareDocumentPosition(next) & dom.window.Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy());
    expect(view.container.querySelector("form")!.closest("details")!.open).toBe(false);
    expect(view.container.querySelectorAll("tbody tr").length).toBe(11);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(store.get().from).toBeNull();
    act(() => store.pick(line.from as unknown as TerrainMeasurePoint));
    fireEvent.click(queries.getByRole("button", { name: words.clear }));
    expect(store.get().from).toBeNull();
    view.unmount();
  }
});

test("typed coordinates measure without a pointer and refuse nonsense", () => {
  const store = createTerrainMeasureStore();
  const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale="en" />);
  const queries = within(view.container);
  fireEvent.click(queries.getByRole("button", { name: "Measure" }));
  expect(queries.getByRole("alert").textContent).not.toBe("");
  for (const [name, value] of [["Latitude A", "50,51"], ["Longitude A", "5.5"], ["Latitude B", "50.51"], ["Longitude B", "5.52"]]) fireEvent.change(queries.getByLabelText(name!), { target: { value } });
  fireEvent.click(queries.getByRole("button", { name: "Measure" }));
  expect(store.get().to).toEqual([5.52, 50.51]);
  expect(queries.getByRole("alert").textContent).toBe("");
  view.unmount();
  expect(store.get().from).toBeNull();
});

test("streamed terrain says why it cannot be measured", () => {
  const view = render(<WorldTerrainMeasurePanel terrainJson={JSON.stringify({ tileUrlTemplate: "x" })} store={createTerrainMeasureStore()} locale="de" />);
  expect(view.container.textContent).toBe("Zum Messen wird ein Gelände mit Höhenraster benötigt. Ein Raster erstellen oder importieren.");
  view.unmount();
});

test("a finger reads the profile by tapping and the value stays after lifting", () => {
  const store = createTerrainMeasureStore();
  const view = render(<WorldTerrainMeasurePanel terrainJson={terrainJson} store={store} locale="en" />);
  act(() => store.set(line.from as unknown as TerrainMeasurePoint, line.to as unknown as TerrainMeasurePoint));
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
