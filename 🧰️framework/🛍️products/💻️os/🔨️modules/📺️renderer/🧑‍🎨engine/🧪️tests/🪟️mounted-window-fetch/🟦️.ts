import { createWindowMountRegistryV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts";
/** 🪟️ The mounted-window fetch law: a `refresh-ui` pass asks the guest only for the windows the mode
 * layout actually mounts. Before this, every pass asked for every window the app DECLARES — in the
 * generation3d editor that meant re-rendering the three generate-mode windows, the generate preview's
 * mesh payload included, on every `flowEvalTick` hop while the user sat in edit mode
 * (`📓️react-hop-latency-2026-09-14.md` §2).
 *
 * 🧫️ Read from `🛠️ShellHelpers/🧫️fixtures/🪟️mounted-window-fetch.json`, the neutral declaration the
 * wgpu shell's own `refresh_ui` window walk is pinned against too. The rule itself lives in
 * `🔨️modules/🎠️kernel`, beside the other `UiDirtyScope` predicates both shells share.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🪟️mounted-window-fetch.json" with { type: "json" };
import type { WindowLayoutNode } from "@semio-tech/ui-layout";
import { normalizeAppLabelsOverlay } from "@semio-tech/framework";
import { partitionRefreshWindowInstancesV1, windowLayoutWindowIdsV1 } from "@semio-tech/framework-kernel";


import React, { act, useEffect } from "react";
import { createRoot } from "react-dom/client";
import debtFixture from "../../🧱️elements/🏛️ShellHost/🪟️mounted-window-refresh/🧪️tests/🧫️fixtures/🔣️.json";
import { partitionSessionWindows, mountedFocusWindowId } from "../../🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { useEffectiveModeLayoutState } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🟢️effective-mode-layout/🟦️.tsx";
import { SpawnedWorkspaceStoreV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🗂️workspace/🟦️.ts";
import { retireSkippedWindowBodies } from "../../🧱️elements/🏛️ShellHost/🪟️mounted-window-refresh/🟦️.ts";

beforeEach(() => { vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true); });
afterEach(() => { vi.unstubAllGlobals(); });

describe("🪟️ mounted-window refresh fetch", () => {
  it("declares the contract both shells answer to", () => {
    expect(fixture.contract.unknownLayoutFetchesEverything).toBe(true);
    expect(fixture.contract.skippedWindowCacheIsDropped).toBe(true);
    expect(fixture.contract.tabsCountAsMounted).toBe(true);
  });

  for (const scenario of fixture.layouts) {
    it(scenario.name, () => {
      expect([...windowLayoutWindowIdsV1(scenario.layout as WindowLayoutNode | null)]).toEqual(scenario.windowIds);
    });
  }

  for (const scenario of fixture.cases) {
    it(scenario.name, () => {
      const { fetched, skipped } = partitionRefreshWindowInstancesV1(scenario.declared, new Set(scenario.mounted));
      expect(fetched.map((instance) => instance.id)).toEqual(scenario.expect.fetched);
      expect(skipped.map((instance) => instance.id)).toEqual(scenario.expect.skipped);
    });
  }

  for (const scenario of fixture.liveContexts) {
    it(scenario.name, () => {
      const declared = ["raster-composite", "raster-navigator", "raster-composite-right"].map(id => ({ id }));
      const { fetched } = partitionSessionWindows(declared, new Set(scenario.mounted));
      expect(fetched.map(instance => instance.id)).toEqual(scenario.expected);
      expect(mountedFocusWindowId(fetched, scenario.focused) ?? null).toEqual(scenario.expectedFocus);
    });
  }

  it("drops the cached body of every skipped window, so mounting it later asks with no hash", () => {
    const scenario = fixture.cases[0]!;
    const cache = new Map(scenario.declared.map((instance) => [`window:${instance.id}`, { hash: `h-${instance.id}` }] as const));
    const { fetched, skipped } = partitionRefreshWindowInstancesV1(scenario.declared, new Set(scenario.mounted));
    for (const instance of skipped) cache.delete(`window:${instance.id}`);
    expect(fetched.map((instance) => cache.get(`window:${instance.id}`)?.hash)).toEqual(scenario.expect.fetched.map((id) => `h-${id}`));
    const remounted = partitionRefreshWindowInstancesV1(scenario.declared, new Set(scenario.declared.map((instance) => instance.id)));
    expect(remounted.skipped).toEqual([]);
    expect(remounted.fetched.filter((instance) => cache.get(`window:${instance.id}`) === undefined).map((instance) => instance.id)).toEqual(scenario.expect.skipped);
  });
});



it("refreshes Navigator and the remaining Composite when the base Composite closes", async () => {
  const scenario = fixture.liveContexts[0]!;
  const composite = "raster-composite";
  const navigator = "raster-navigator";
  const split = "raster-composite-right";
  const layout = (ids: readonly string[]): WindowLayoutNode => ({
    kind: "stack",
    children: ids.map(id => id === split ? { kind: "window", windowKindId: composite, instanceId: id } : { kind: "window", windowKindId: id }),
  });
  type Ports = Parameters<typeof useEffectiveModeLayoutState>[0];
  const session = {
    pluginId: "raster", instanceId: 1,
    app: { id: "raster-editor", windowKinds: [composite, navigator].map(id => ({ id, bodyKey: `${id}.body` })) },
  } as NonNullable<Ports["session"]>;
  const refreshUi = vi.fn(async () => {});
  const ports: Omit<Ports, "shellLayout"> = {
    activeSpawnedEntry: undefined, activeSpawnedApp: undefined, spawnedWorkspacesRef: { current: new SpawnedWorkspaceStoreV1() },
    session, extraWindowInstances: [{ id: split, windowKindId: composite, title: "Right" }],
    appLabelsOverlay: normalizeAppLabelsOverlay(undefined), uiTerminology: "native", uiLocale: "en",
    effectiveModeLayoutRef: { current: null }, mountedWindowIdsRef: { current: new Set() }, mountedWindowOwnersRef: createWindowMountRegistryV1(),
    sessionRef: { current: session }, unmountedSkippedWindowBodiesRef: { current: new Map() },
    refreshUi, dropForRetiredInstance: () => false, dispatch: vi.fn(), noteShellCommand: vi.fn(),
  };
  function Host({ ids }: { readonly ids: readonly string[] }) {
    useEffectiveModeLayoutState({ ...ports, shellLayout: layout(ids) });
    return null;
  }
  const root = createRoot(document.createElement("div"));
  try {
    await act(async () => root.render(React.createElement(Host, { ids: [composite, ...scenario.mounted] })));
    expect(refreshUi).not.toHaveBeenCalled();
    await act(async () => root.render(React.createElement(Host, { ids: scenario.mounted })));
    expect(refreshUi).toHaveBeenCalledExactlyOnceWith(session, { kind: "partial", windowBodies: [`${navigator}.body`, `${composite}.body`] });
    expect([...ports.mountedWindowIdsRef.current]).toEqual(scenario.mounted);
  } finally {
    await act(async () => root.unmount());
  }
});

for (const row of debtFixture.cases) it(`React mounting observes owed bodies: ${row.id}`, async () => {
  let debt: ReadonlyMap<string, string> = new Map(row.previous as [string, string][]);
  let release!: () => void;
  const blocked = new Promise<void>(resolve => { release = resolve; });
  const work = retireSkippedWindowBodies(row.skipped, () => debt, value => { debt = value; }, async () => blocked);
  const observed: string[] = [];
  function MountedWindows() {
    useEffect(() => {
      const mounted = new Set(row.mounted);
      observed.push(...new Set([...debt].filter(([id]) => mounted.has(id)).map(([, body]) => body)));
      debt = new Map([...debt].filter(([id]) => !mounted.has(id)));
    }, []);
    return React.createElement("main", { "data-mounted": row.mounted.join(",") });
  }
  const container = document.createElement("div");
  const root = createRoot(container);
  try {
    await act(async () => { root.render(React.createElement(MountedWindows)); });
    release();
    await work;
    expect(observed).toEqual(row.owedAtMount);
    expect([...debt]).toEqual(row.remaining);
  } finally {
    release();
    await work;
    await act(async () => { root.unmount(); });
  }
});
