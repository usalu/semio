/** 🔁️ Which channel a guest's `dispatchAction` host effect re-enters, over
 * `🧫️fixtures/🔁️host-effect-invocation/🔣️.json`. Both renderer targets answer through
 * {@link hostEffectInvocationV1} with the address {@link resolveProgramCommandAddressV1} resolves: React's
 * `encodeEffect*Invocation` and the wgpu frame worker's contributions re-arm. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔁️host-effect-invocation/🔣️.json";
import { type PluginManifest } from "../../🗣️contributions-and-examples/🟦️.ts";
import { commandResolutionTargetV1, hostEffectInvocationV1, resolveProgramCommandAddressV1, type HostEffectDispatchScope } from "../../🔁️host-effects-choices-and-fault-notices/🟦️.ts";

const scope = fixture.scope as HostEffectDispatchScope;
const commandIds = fixture.appCommandIds as readonly string[];
const ids = (values: readonly string[]) => values.map((id) => ({ id }));
const resolve = (row: { readonly action: string; readonly scope?: Partial<HostEffectDispatchScope>; readonly appCommandIds?: readonly string[] }) => {
  const rowScope = { ...scope, ...row.scope };
  return resolveProgramCommandAddressV1({
    pluginId: rowScope.pluginId,
    app: { id: rowScope.appId, commands: ids(row.appCommandIds ?? commandIds), modes: Object.entries(fixture.modeCommandIds).map(([id, commands]) => ({ id, commands: ids(commands) })) },
    activeModeId: rowScope.modeId,
  }, row.action);
};

describe("🔁️ host effect invocation", () => {
  for (const row of fixture.cases) {
    test(`${row.action} re-enters the ${row.expect.kind} channel${row.args && "windowId" in row.args ? ` for ${row.args.windowId}` : ""}`, () => {
      const answered = hostEffectInvocationV1({ ...scope, ...row.scope }, resolve(row), row.action, row.args, row.windowInstances);
      expect(answered.kind).toBe<string>(row.expect.kind);
      expect(JSON.parse(JSON.stringify(answered.invocation))).toEqual(row.expect.invocation);
    });
  }

  test("a reserved verb addressed as an app command is exactly the defect this rule removes", () => {
    const reserved = fixture.cases.find((row) => row.action === "toolRunStart")!;
    expect(commandIds).not.toContain(reserved.action);
    expect(resolve(reserved)).toBeNull();
    expect(hostEffectInvocationV1(scope, resolve({ action: reserved.action, appCommandIds: [...commandIds, reserved.action] }), reserved.action, reserved.args as Record<string, unknown>).kind).toBe("command");
  });

  test("the program's declarations come off the manifest the host already holds", () => {
    const manifest = { pluginId: scope.pluginId, label: "", version: "1", apps: [{ id: scope.appId, commands: ids(commandIds) }, { id: "other", commands: [{ id: "elsewhere" }] }], workflows: [], examples: [] } as unknown as PluginManifest;
    const target = commandResolutionTargetV1(manifest, scope.appId, scope.modeId)!;
    expect(resolveProgramCommandAddressV1(target, "setActiveExample")?.owner).toEqual({ app: { pluginId: scope.pluginId, appId: scope.appId } });
    expect(resolveProgramCommandAddressV1(target, "syncPlugin")).toBeNull();
    expect(commandResolutionTargetV1(manifest, "missing")).toBeNull();
  });
});
