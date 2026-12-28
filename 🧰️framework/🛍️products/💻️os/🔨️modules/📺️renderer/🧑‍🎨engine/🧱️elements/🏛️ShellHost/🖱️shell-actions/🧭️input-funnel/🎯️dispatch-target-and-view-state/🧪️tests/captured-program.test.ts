/** 🎯️ A control built for one program addresses exactly it, whatever took focus meanwhile. */
import { describe, expect, it } from "vitest";
import { buildActiveExampleAction } from "../../../../../🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { resolveDispatchTarget } from "../🟦️.ts";

const app = { id: "draw", controllerId: "c" };
const spawnedApps = [{ id: "space-1", pluginId: "p", appId: "draw", instanceId: 7 }, { id: "space-2", pluginId: "p", appId: "draw", instanceId: 8 }];
const resolve = (action: ReturnType<typeof buildActiveExampleAction>, ids = spawnedApps.map((entry) => entry.id)) => resolveDispatchTarget({
  hostMode: true,
  panel: { spawnedApps },
  loadedPlugins: [{ handle: { pluginId: "p" }, manifest: { apps: [app] } }],
  activeWindowIdRef: { current: "space-2::page" },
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
