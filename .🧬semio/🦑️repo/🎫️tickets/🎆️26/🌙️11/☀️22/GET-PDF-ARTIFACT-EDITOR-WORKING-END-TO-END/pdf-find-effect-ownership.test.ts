import { describe, expect, test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (path: string) => import(pathToFileURL(resolve(process.cwd(), path)).href);
const { hostEffectInvocationV1 } = await load("🧰️framework/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts");
const { shellEffectOwnerIsCurrentV1 } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🟦️.ts");

const scope = { pluginId: "pdf", appId: "reader", modeId: "read", windowKindId: "page", windowInstanceId: "page-1" };
const origin = { pluginId: "pdf", appId: "reader", controllerId: "pdf-controller", sessionInstanceId: 7, document: { runtimeKey: "doc", clientInstanceId: "mount-1", scope: null } };
const session = { pluginId: "pdf", instanceId: 7, app: { id: "reader", controllerId: "pdf-controller" } };
const current = { presentation: origin, mounted: origin, primary: session, spawned: [] };

describe("Find continuation host ownership", () => {
  test("an exact target window keeps its generation and instance address", () => {
    const result = hostEffectInvocationV1(scope, null, "continue-find", { windowId: "find-2", windowKindId: "find", generation: "42" }, [{ id: "find-1", windowKindId: "find" }, { id: "find-2", windowKindId: "find" }]);
    expect(result.kind).toBe("action");
    expect(result.invocation.address).toEqual({ pluginId: "pdf", appId: "reader", modeId: "read", windowKindId: "find", windowInstanceId: "find-2", actionId: "continue-find" });
    expect(result.invocation.arguments.generation).toBe("42");
  });

  test("a kind used as window ID is retained as a distinct address", () => {
    const result = hostEffectInvocationV1(scope, null, "set-query", { windowId: "find", windowKindId: "find", text: "A", extra: "continue" }, [{ id: "find-1", windowKindId: "find" }, { id: "find-2", windowKindId: "find" }]);
    expect(result.invocation.address.windowInstanceId).toBe("find");
    expect(result.invocation.address.windowKindId).toBe("find");
  });

  test("owner expires on replacement of the plugin instance or document mount", () => {
    const owner = { presentation: origin, source: origin };
    expect(shellEffectOwnerIsCurrentV1(owner, current)).toBe(true);
    const reopened = { ...origin, document: { ...origin.document, clientInstanceId: "mount-2" } };
    expect(shellEffectOwnerIsCurrentV1(owner, { ...current, presentation: reopened, mounted: reopened })).toBe(false);
    expect(shellEffectOwnerIsCurrentV1(owner, { ...current, primary: { ...session, instanceId: 8 } })).toBe(false);
  });

  test("one spawned PDF instance cannot be replaced by another", () => {
    const primary = { pluginId: "shell", instanceId: 1, app: { id: "shell", controllerId: "shell-controller" } };
    const presenter = { pluginId: "shell", appId: "shell", controllerId: "shell-controller", sessionInstanceId: 1, document: null };
    const owner = { presentation: presenter, source: origin };
    const state = { presentation: presenter, mounted: origin, primary, spawned: [{ pluginId: "pdf", appId: "reader", instanceId: 7 }] };
    expect(shellEffectOwnerIsCurrentV1(owner, state)).toBe(true);
    expect(shellEffectOwnerIsCurrentV1(owner, { ...state, spawned: [{ pluginId: "pdf", appId: "reader", instanceId: 8 }] })).toBe(false);
  });
});
