/** 🎯️ A control built for one program addresses exactly it, whatever took focus meanwhile. */
import { describe, expect, it } from "vitest";
import type { ShellInputActionV1 } from "../../../../🎯️input-ledger/🟦️.ts";
import { buildActiveExampleAction } from "../../../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { resolveDispatchTarget } from "../🟦️.ts";
import fixture from "./command-program.json";
import toolFixture from "./captured-tool-program.json";

const app = { id: "draw", controllerId: "c" };
const spawnedApps = [{ id: "space-1", pluginId: "p", appId: "draw", instanceId: 7 }, { id: "space-2", pluginId: "p", appId: "draw", instanceId: 8 }];
const resolve = (action: ShellInputActionV1, ids = spawnedApps.map((entry) => entry.id), focus = "space-2::page") => resolveDispatchTarget({
  hostMode: true,
  panel: { spawnedApps },
  loadedPlugins: [{ handle: { pluginId: "p" }, manifest: { apps: [app] } }],
  activeWindowIdRef: { current: focus },
  spawnedIdsRef: { current: ids },
  contributorInstancesRef: { current: new Map() },
  session: { pluginId: "host", instanceId: 1, app: { id: "home", controllerId: "h" }, viewState: {} },
  action,
} as unknown as Parameters<typeof resolveDispatchTarget>[0]);

describe("an example picker's captured program", () => {
  const captured = { pluginId: "p", appId: "draw", instanceId: 7, spawnedId: "space-1" };

  it("wins over the window in focus", () => {
    expect(resolve(buildActiveExampleAction("c", "one")).targetSession.instanceId).toBe(8);
    expect(resolve(buildActiveExampleAction("c", "one", captured))).toMatchObject({ targetSpawnedId: "space-1", targetMissing: false, targetSession: { instanceId: 7 } });
  });

  it("is missing once that program closed", () => {
    expect(resolve(buildActiveExampleAction("c", "one", captured), ["space-2"]).targetMissing).toBe(true);
  });
});

describe("an app-wide tool's captured program", () => {
  for (const { focus, live, hostWindowId, accepted, shortcut } of toolFixture.cases) {
    it(`keeps the tool's owner for pane ${focus} and shortcut ${String(shortcut)}`, () => {
      const result = resolve({
        controllerId: "c", action: "setActiveTool", args: { toolId: "paintBrush", expectedGeneration: 1 },
        targetProgram: toolFixture.owner, shortcutWindow: shortcut === undefined ? undefined : { id: shortcut, mount: null },
      }, live, focus);
      expect(!result.targetMissing).toBe(accepted);
      expect(result.hostWindowId ?? null).toBe(hostWindowId);
      if (accepted) expect(result.targetSession.instanceId).toBe(toolFixture.owner.instanceId);
    });
  }
});

describe("an app-wide command", () => {
  const windows = { primary: "pane-top", detached: "space-1::pane" };
  for (const { focus, window, shared, owner } of fixture.cases) {
    it(`selects ${owner} for ${JSON.stringify({ focus, window, shared })}`, () => {
      const host = { id: "draw", controllerId: "c" };
      const child = shared ? host : { id: "measure", controllerId: "m" };
      const id = (value: string | null) => value === null ? null : windows[value as keyof typeof windows];
      const result = resolveDispatchTarget({
        hostMode: true,
        panel: { spawnedApps: [{ id: "space-1", pluginId: "p", appId: child.id, instanceId: 7 }] },
        loadedPlugins: [{ handle: { pluginId: "p" }, manifest: { apps: [child] } }],
        activeWindowIdRef: { current: id(focus) },
        spawnedIdsRef: { current: ["space-1"] },
        contributorInstancesRef: { current: new Map() },
        session: { pluginId: "p", instanceId: 1, app: host, viewState: {} },
        action: {
          controllerId: host.controllerId, action: "scopeProbe",
          commandAddress: { owner: { app: { pluginId: "p", appId: host.id } }, commandId: "scopeProbe" },
          args: window === null ? undefined : { windowId: id(window) },
        },
      } as unknown as Parameters<typeof resolveDispatchTarget>[0]);
      expect(result.targetSession.instanceId).toBe(owner === "primary" ? 1 : 7);
      if (window !== null) expect(result.hostWindowId).toBe(id(window));
    });
  }
});
