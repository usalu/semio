/** 🎯️ A committed utility request applies once per revision, never on first sight. */
import { describe, expect, it } from "vitest";
import { DatabaseSync } from "node:sqlite";
import { filterSupersededWindowPagesV1 } from "../../🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import windowPages from "./window-pages.json";
import type { WindowEngagement } from "@semio-tech/framework";
import { applyProgramUtilitiesV1, applyRequestedUtilitiesV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🟦️.ts";
import { renderHook } from "@testing-library/react";
import { createBuiltNodeStoreCacheV1 } from "../../🧱️elements/🏛️ShellHost/🧱️built-node-stores/🟦️.ts";
import { createSpawnedRefreshLedgerV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import { useDocumentServicesState } from "../../🧱️elements/🏛️ShellHost/🛫️spawned-session/🔶️document-services/🟦️.ts";
import programs from "./programs.json";
import lifetime from "./lifetime.json";

const engagement = (revision?: number): WindowEngagement => (revision === undefined ? {} : { requestedUtility: { utility: "select", revision } });

describe("requested utility", () => {
  it("records the first sight, applies a newer revision once and ignores a repeat", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(4) }, write);
    expect(written).toEqual([]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(4) }, write);
    expect(written).toEqual([]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(5) }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement(5) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

  it("applies the first request of a window that was first seen without one", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement() }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement(1) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

  it("resets revisions when a different session reuses a window id", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(8) }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement() }, write, true);
    applyRequestedUtilitiesV1(ledger, { w: engagement(1) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

});

it("keeps revisions, activities, measures and controls with their program through replacement and loss", async () => {
  const values = new Map<string, Record<string, unknown>>();
  const writes: unknown[] = [];
  const windows = [{ id: "main", windowKindId: "canvas" }];
  const app = { id: "editor", panelTabs: [], windowKinds: [{ id: "canvas", utilities: ["draw", "select"] }], utilities: [{ id: "draw" }, { id: "select" }] };
  let reply = {};
  const loadedPluginsRef = { current: [{ manifest: { apps: [app] }, handle: { pluginId: "paint", refreshUi: async () => reply } }] };
  const core = {
    uiLocale: "de-CH", loadedPluginsRef, session: null, focusedProgram: null, sessionRef: { current: null },
    dispatch: ({ type, value }: { type: string; value: unknown }) => {
      if (type.startsWith("SET_SPAWNED_WINDOW_")) values.set(type, typeof value === "function" ? value(values.get(type) ?? {}) : value);
    },
    spawnedRefreshSlotsRef: { current: new Map() }, spawnedRefreshLedgerRef: { current: createSpawnedRefreshLedgerV1(() => new Map()) },
    spawnedWorkspacesRef: { current: { read: () => ({ windows, generation: 1 }) } },
    spawnedIdsRef: { current: ["left", "right"] }, activeWindowIdRef: { current: null },
    treeWindowSchedulerRef: { current: { viewStateFields: () => ({}) } },
    builtNodeStoreCacheRef: { current: createBuiltNodeStoreCacheV1() },
    activeUtilityByWindowIdRef: { current: {} }, toolRegisters: { read: () => null },
    writeUtilityRegister: (id: string, utility: string | null) => writes.push([id, utility]),
    publishContributions: async () => ({ status: "published" }),
  };
  const visibility = programs.visibility;
  const left = { id: visibility.owner, pluginId: "paint", appId: app.id, instanceId: visibility.instance };
  const hostWindow = visibility.owner + "::" + visibility.window;
  const { result, rerender, unmount } = renderHook((mounted: boolean) => useDocumentServicesState({
    core: { ...core, focusedSpawnedId: left.id, panel: { spawnedApps: [left] }, shellLayout: mounted
      ? { kind: "window", windowKindId: "canvas", instanceId: hostWindow }
      : { kind: "stack", children: [] } } as never,
  }), { initialProps: true });
  const refresh = (id: string, instanceId: number) => result.current.refreshSpawnedUi({ id, pluginId: "paint", appId: app.id, instanceId } as never, {} as never);
  const deliver = async ([id, instanceId, revision, utility]: (typeof programs.events)[number]) => {
    const requestedUtility = { revision, utility };
    reply = { windows: [], panels: [], engagements: { hash: String(revision), value: { main: { requestedUtility }, foreign: { requestedUtility } } }, measures: { hash: "m", value: { main: [] } } };
    await refresh(String(id), Number(instanceId));
  };
  for (const event of programs.events) await deliver(event);
  expect.soft(writes).toEqual(programs.writes);
  const keys = (name: string) => Object.keys(values.get("SET_SPAWNED_WINDOW_" + name) ?? {}).sort();
  for (const name of ["ENGAGEMENTS", "MEASURES", "ACTIVITY"]) expect.soft(keys(name)).toEqual(programs.live);
  writes.length = 0;
  for (const { mounted, revision, utility } of visibility.events) {
    rerender(mounted);
    const requestedUtility = { revision, utility };
    reply = { engagements: { hash: String(revision), value: { [visibility.window]: { requestedUtility } } } };
    await refresh(visibility.owner, visibility.instance);
  }
  await deliver(programs.events.findLast(([id]) => id === "right")!);
  expect(writes).toEqual(visibility.writes);
  windows.splice(0, 1, { id: "detail", windowKindId: "canvas" }, { id: "plan", windowKindId: "canvas" });
  loadedPluginsRef.current = [];
  await refresh("left", 3);
  for (const name of ["ENGAGEMENTS", "MEASURES"]) expect.soft(keys(name)).toEqual(programs.afterLoss);
  expect(keys("ACTIVITY")).toEqual(programs.unavailable);
  unmount();
});

it("applies the same trace in primary sessions without accepting a foreign window", () => {
  const app = { windowKinds: [{ id: "canvas", utilities: ["draw", "select"] }], utilities: [{ id: "draw" }, { id: "select" }] };
  const writes: unknown[] = [];
  const caches = new Map<number, Map<string, { hash: string; value: unknown }>>();
  for (const [id, instanceId, revision, utility] of programs.events) {
    const cache = caches.get(Number(instanceId)) ?? new Map();
    caches.set(Number(instanceId), cache);
    const requestedUtility = { revision, utility };
    cache.set("engagements", { hash: String(revision), value: { main: { requestedUtility }, foreign: { requestedUtility } } });
    applyProgramUtilitiesV1(cache, app as never, [{ id: "main", windowKindId: "canvas" }], null, (window, choice) => writes.push([id + "::" + window, choice]));
  }
  expect(writes).toEqual(programs.writes);
});

it("keeps revisions through hiding and starts a fresh ledger after retirement", () => {
  const app = { windowKinds: [{ id: "canvas", utilities: lifetime.offered }], utilities: lifetime.registered.map(id => ({ id })) };
  const writes: unknown[] = [];
  const cache = new Map<string, { hash: string; value: unknown }>();
  const windows = [{ id: lifetime.window, windowKindId: "canvas" }];
  for (const [state, revision, utility] of lifetime.events) {
    const requestedUtility = { revision, utility };
    cache.set("engagements", { hash: String(revision), value: { [lifetime.window]: { requestedUtility } } });
    applyProgramUtilitiesV1(cache, app as never, state === "mounted" ? windows : [], null, (_, choice) => writes.push(choice), state === "retired" ? [] : windows);
  }
  expect(writes).toEqual(lifetime.writes);
});

it("keeps an unchanged window and sibling when another window's page projection changes", () => {
  const keys = windowPages.windows.map(({ id }) => id);
  const fields = new Map(windowPages.windows.map(({ id, currentRows }) => [id, { treeViewportRows: currentRows }]));
  const windows = keys.map(key => ({ key, hash: key, value: key }));
  const request = { viewState: { treeViewportRows: windowPages.requestedRows }, windows: windows.slice(0, 2) };
  const response = { windows, measures: { key: "measures", hash: "measure", value: {} } };
  const accepted = filterSupersededWindowPagesV1(request, response, key => fields.get(key) ?? {});
  using oracle = new DatabaseSync(":memory:");
  const available = oracle.prepare("select ? is null or ? = ? as accepted");
  const expected = keys.filter((id, index) => available.get(index < 2 ? id : null, windowPages.requestedRows, fields.get(id)!.treeViewportRows)?.accepted === 1);
  expect(expected).toEqual(windowPages.expected);
  expect(accepted.windows?.map(window => window.key)).toEqual(expected);
  expect(accepted.measures).toBe(response.measures);
});
