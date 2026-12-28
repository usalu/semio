import { afterEach, expect, it, vi } from "vitest";
import { act, cleanup, render } from "@testing-library/react";
import { StrictMode } from "react";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { WindowInstanceIdContext } from "../../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { createWorldInstanceCelebrations, useWorldDropCelebrations, useCelebratingWorldInstanceIds, WorldInstanceCelebrationsContext } from "../🟦️.ts";
import cases from "./drops.json";
import placement from "../../../../../🧪️tests/🧫️fixtures/🗂️catalogue-receipts/🔣️.json";

afterEach(() => { cleanup(); vi.useRealTimers(); });

it("expires stamps independently and ignores cancellation from a replaced stamp", () => {
  vi.useFakeTimers();
  const ledger = createWorldInstanceCelebrations();
  const cancel = ledger.stamp(cases.after, cases.durationMs);
  ledger.stamp([cases.id], cases.renewMs);
  cancel();
  expect([...ledger.snapshot()]).toEqual([cases.id]);
  vi.advanceTimersByTime(cases.durationMs);
  expect([...ledger.snapshot()]).toEqual([cases.id]);
  vi.advanceTimersByTime(cases.renewMs - cases.durationMs);
  expect(ledger.snapshot().size).toBe(0);
  expect(vi.getTimerCount()).toBe(0);
});

it("isolates pending and visible drops by mounted pane and retires them with the document", () => {
  vi.useFakeTimers();
  const owners = new LocalDocumentOwnerRegistryV1();
  const stores = new Map<string, ReturnType<typeof createWorldInstanceCelebrations>>();
  function Layer() {
    return <output>{[...useCelebratingWorldInstanceIds()].join(",")}</output>;
  }
  function Pane({ name }: { name: string }) {
    const store = useWorldDropCelebrations("model", "world");
    stores.set(name, store);
    return <WorldInstanceCelebrationsContext.Provider value={store}><Layer /></WorldInstanceCelebrationsContext.Provider>;
  }
  const scene = (id: string, sessionInstanceId: number) => {
    const owner = owners.acquire({ pluginId: "draw", appId: "model", sessionInstanceId, runtimeKey: "test", clientInstanceId: "local" });
    return <StrictMode><LocalDocumentOwnerContext.Provider value={owner}>
      <WindowInstanceIdContext.Provider value={id}><Pane name="left"/><Pane name="right"/></WindowInstanceIdContext.Provider>
    </LocalDocumentOwnerContext.Provider></StrictMode>;
  };
  const rows = (ids: string[]) => ids.map(id => ({ id }));
  const view = render(scene("one", 1));
  const read = () => [...view.container.querySelectorAll("output")].map(node => node.textContent);
  const old = stores.get("left")!;
  old.begin(cases.id);
  act(() => {
    stores.get("right")!.observe(rows(cases.after));
    old.observe(rows(cases.after));
  });
  expect(read()).toEqual([cases.id, ""]);
  old.begin(cases.id);
  view.rerender(scene("two", 1));
  act(() => old.observe(rows(cases.after)));
  expect(old.snapshot().size).toBe(0);
  expect(read()).toEqual(["", ""]);
  stores.get("left")!.begin(cases.id);
  view.rerender(scene("two", 2));
  act(() => stores.get("left")!.observe(rows(cases.after)));
  expect(read()).toEqual(["", ""]);
  const live = stores.get("right")!;
  act(() => { live.stamp([cases.id]); });
  expect(read()).toEqual(["", cases.id]);
  act(() => owners.retireAll());
  act(() => { live.stamp([cases.id]); });
  expect(read()).toEqual(["", ""]);
  view.unmount();
  expect(vi.getTimerCount()).toBe(0);
});

it("matches pending drops across reordered projections without claiming a collaborator's insertion", () => {
  vi.useFakeTimers();
  const ledger = createWorldInstanceCelebrations();
  const { first, second, remote } = placement;
  ledger.begin(first);
  ledger.begin(second);
  ledger.observe([{ id: remote }]);
  expect([...ledger.snapshot()]).toEqual([]);
  ledger.observe([{ id: remote }, { id: second }]);
  expect([...ledger.snapshot()]).toEqual([second]);
  ledger.observe([{ id: first }, { id: second }, { id: remote }]);
  expect([...ledger.snapshot()]).toEqual([second, first]);
  vi.runAllTimers();
  ledger.observe([{ id: first }, { id: second }]);
  expect(ledger.snapshot().size).toBe(0);
});

it("expires an unpublished drop without highlighting later insertions", () => {
  vi.useFakeTimers();
  const ledger = createWorldInstanceCelebrations();
  ledger.begin(placement.first);
  vi.runAllTimers();
  ledger.observe([{ id: placement.first }]);
  expect(ledger.snapshot().size).toBe(0);
  expect(vi.getTimerCount()).toBe(0);
});
