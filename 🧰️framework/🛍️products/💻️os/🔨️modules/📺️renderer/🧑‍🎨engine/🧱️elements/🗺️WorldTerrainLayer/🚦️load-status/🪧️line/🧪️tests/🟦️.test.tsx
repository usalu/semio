// @vitest-environment jsdom
import { afterAll, expect, test } from "vitest";
import { JSDOM } from "jsdom";
import fixture from "../../🧪️tests/🔣️.json" with { type: "json" };
import { createTerrainStatusStore, type TerrainLoadStatus } from "../../🟦️.ts";

const dom = new JSDOM("<!doctype html><body></body>");
const names = ["window", "document", "navigator", "Node", "Element", "HTMLElement", "MutationObserver", "getComputedStyle", "IS_REACT_ACT_ENVIRONMENT"] as const;
const previous = names.map((name) => [name, Object.getOwnPropertyDescriptor(globalThis, name)] as const);
for (const name of names) Object.defineProperty(globalThis, name, { configurable: true, writable: true, value: name === "IS_REACT_ACT_ENVIRONMENT" ? true : name === "window" ? dom.window : (dom.window as unknown as Record<string, unknown>)[name] });

const { act, cleanup, fireEvent, render, within } = await import("@testing-library/react");
const { WorldTerrainStatusLine } = await import("../🟦️.tsx");

afterAll(() => {
  cleanup();
  for (const [name, descriptor] of previous) if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name);
});

test("progress and failure are exposed to assistive technology in both languages", () => {
  for (const locale of ["en", "de"] as const) {
    const store = createTerrainStatusStore();
    const view = render(<WorldTerrainStatusLine store={store} locale={locale} />);
    const queries = within(view.container);
    for (const row of fixture.notices) {
      act(() => store.publish(row.status as TerrainLoadStatus));
      expect(queries.getByRole("status").textContent, `${row.id} ${locale}`).toBe(row[locale].progress);
      expect(queries.getByRole("alert").textContent, `${row.id} ${locale}`).toBe(row[locale].alert);
      expect(queries.queryAllByRole("button").length, `${row.id} ${locale}`).toBe(Number(row.retry) + Number(row.cancel));
    }
    view.unmount();
  }
});

test("the named buttons reach the bound layer", () => {
  const store = createTerrainStatusStore();
  const calls: string[] = [];
  store.bind({ retry: () => calls.push("retry"), cancel: () => calls.push("cancel") });
  const view = render(<WorldTerrainStatusLine store={store} locale="de" />);
  act(() => store.publish({ kind: "tiles", total: 4, loaded: 1, failed: 1, retrying: 0, stopped: false, pick: false }));
  fireEvent.click(within(view.container).getByRole("button", { name: "Erneut versuchen" }));
  fireEvent.click(within(view.container).getByRole("button", { name: "Laden abbrechen" }));
  expect(calls).toEqual(["retry", "cancel"]);
});
