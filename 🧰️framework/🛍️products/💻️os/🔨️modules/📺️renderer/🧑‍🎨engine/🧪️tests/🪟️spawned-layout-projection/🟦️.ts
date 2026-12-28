import choiceCases from "./tool-choice.json";
import { noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts";
import { nextCanvasInputOrderV1, toolChoiceForShellV1 } from "../../🧱️elements/🏛️ShellHost/🧰️tool-choice/🟦️.ts";
import toolCases from "./tool-registers.json";
import { createToolRegistersV1, resolveUtilityActivationV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import scopeCases from "./scope.cases.json";
/** 🧪️ The neutral spawned-layout vectors agree with the schema and existing layout traversal. */
import Ajv from "ajv";
import { stepModeIdV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";
import { coalesceSpawnedRefreshV1, type SpawnedRefreshSlotV1 } from "../../🧱️elements/🏛️ShellHost/🛫️spawned-session/🔶️document-services/🧵️refresh-coalescing/🟦️.ts";
import { SpawnedWorkspaceStoreV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🗂️workspace/🟦️.ts";
import { buildDispatchViewState, resolveDispatchTarget } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { describe, expect, it } from "vitest";
import { collectWindowIds, type WindowLayoutNode } from "@semio-tech/ui-layout";
import { windowLayoutWindowIdsV1 } from "@semio-tech/framework-kernel";
import canonicalSchema from "../../../../../../../🔨️modules/🖱️ui/🧬️contract/🖼️presentation/📐️layout/🧬️schema/🔣️.json";
import schema from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🔣️layout-projection.schema.json";
import fixture from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🧪️tests/🔣️projection.json";
import { projectSpawnedGuestLayoutV1, spawnedProgramViewStateV1, renameLayoutWindowIdsV1, spawnedGuestLayoutToShellV1, spawnedShellLayoutToGuestV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";

const validate = new Ajv({ strict: false }).addSchema(canonicalSchema).compile(schema);

describe("spawned layout inventory", () => {
  for (const row of fixture.cases) it(row.name, () => {
    const layout = row.layout as WindowLayoutNode;
    if ("error" in row && row.error === "invalid-layout") {
      expect(validate({ layout, windowKinds: row.kinds })).toBe(false);
      return;
    }
    expect(validate({ layout, windowKinds: row.kinds })).toBe(true);
    const projected = projectSpawnedGuestLayoutV1(layout, row.kinds);
    if ("error" in row && row.error) {
      expect(projected).toEqual({ ok: false, error: row.error });
      return;
    }
    expect(validate({ layout, windowKinds: row.kinds })).toBe(true);
    expect(projected).toEqual({ ok: true, windows: row.expected });
    if (!projected.ok) throw new Error(projected.error);
    const ids = projected.windows.map(window => window.id);
    expect(ids).toEqual(collectWindowIds(layout));
    expect(ids).toEqual([...windowLayoutWindowIdsV1(layout)]);
    const shell = spawnedGuestLayoutToShellV1(row.owner, layout, row.kinds);
    expect(shell).not.toBeNull();
    expect(collectWindowIds(shell!)).toEqual(ids.map(id => `${row.owner}::${id}`));
    expect(spawnedShellLayoutToGuestV1(row.owner, shell!, row.kinds)).toEqual(renameLayoutWindowIdsV1(layout, id => id));
    if (ids.length > 0) expect(spawnedShellLayoutToGuestV1(`${row.owner}-foreign`, shell!, row.kinds)).toBeNull();
  });

  it("rejects empty identifiers and ownership collisions", () => {
    const kinds = [{ id: "grid", bodyKey: "worksheet" }];
    expect(validate({ layout: { kind: "window", windowKindId: "grid", instanceId: "" }, windowKinds: kinds })).toBe(false);
    expect(spawnedGuestLayoutToShellV1("", { kind: "window", windowKindId: "grid" }, kinds)).toBeNull();
    expect(spawnedGuestLayoutToShellV1("book", { kind: "window", windowKindId: "grid", instanceId: "other::grid" }, kinds)).toBeNull();
    const nestedOwner = spawnedGuestLayoutToShellV1("book::inner", { kind: "window", windowKindId: "grid" }, kinds);
    expect(nestedOwner && collectWindowIds(nestedOwner)).toEqual(["book::inner::grid"]);
    expect(nestedOwner && spawnedShellLayoutToGuestV1("book::inner", nestedOwner, kinds)).toEqual({ kind: "window", windowKindId: "grid", instanceId: "grid" });
  });
});


it("routes a mounted dynamic guest window to its spawned owner and inventory", () => {
  const entry = { id: "workbook-2", pluginId: "xlsx", appId: "editor", instanceId: 42, label: "Workbook", breadcrumb: [] };
  const app = { id: "editor", controllerId: "xlsx-editor", windowKinds: [{ id: "grid", bodyKey: "worksheet" }], panelTabs: [] };
  const primary = { pluginId: "home", instanceId: 1, app: { id: "home", controllerId: "home", windowKinds: [], panelTabs: [] }, viewState: {} };
  const store = new SpawnedWorkspaceStoreV1();
  const workspace = store.seed(entry, { kind: "ephemeral", slotId: entry.id }, { kind: "stack", children: [{ kind: "window", windowKindId: "grid" }, { kind: "window", windowKindId: "grid", instanceId: "grid-2" }] }, app.windowKinds, "edit");
  const action = { controllerId: "xlsx-editor", action: "set-cell" };
  const hostWindowId = "workbook-2::grid-2";
  const ports = { hostMode: true, panel: { spawnedApps: [entry] }, loadedPlugins: [{ handle: { pluginId: "xlsx" }, manifest: { apps: [app] } }], activeWindowIdRef: { current: hostWindowId }, spawnedIdsRef: { current: [entry.id] }, contributorInstancesRef: { current: new Map() }, session: primary, action };
  for (const row of scopeCases) {
    const commandAddress = row.command ? { owner: { app: { pluginId: row.plugin, appId: row.app } }, commandId: row.action } : undefined;
    const routed = resolveDispatchTarget({ ...ports, activeWindowIdRef: { current: row.focus }, action: { controllerId: row.controller, action: row.action, commandAddress } } as never);
    expect([routed.targetSession.instanceId, routed.hostWindowId ?? null]).toEqual([row.instance, row.window]);
  }
  const target = resolveDispatchTarget(ports as never);
  expect([target.targetSpawnedId, target.targetSession.pluginId, target.targetSession.instanceId]).toEqual([entry.id, "xlsx", 42]);
  const dispatch = buildDispatchViewState({
    spawnedIdsRef: ports.spawnedIdsRef, extraWindowInstancesRef: { current: [] }, applyLeftoverInteractionView: () => {}, uiLocale: "en", uiTerminology: "native", identityRef: { current: null }, activeUtilityByWindowIdRef: { current: { "workbook-2::grid": "pan", "workbook-2::grid-2": null, "workbook-2::closed": "zoom", grid: "draw" } }, activeWindowIdRef: { current: "grid" }, mountedWindowIds: new Set(["workbook-2::grid", hostWindowId]), hostWindowId, targetSpawnedId: target.targetSpawnedId, targetSession: target.targetSession, action, spawnedWindows: workspace.windows,
  } as never);
  expect(dispatch.dispatchWindowId).toBe("grid-2");
  expect(dispatch.baseDispatchViewState.activeUtilityByWindowId).toEqual({ grid: "pan", "grid-2": null });
  expect(dispatch.baseDispatchViewState.focusedWindowId).toBeUndefined();
  expect(dispatch.baseDispatchViewState.windowInstances).toEqual([{ id: "grid", windowKindId: "grid" }, { id: "grid-2", windowKindId: "grid" }]);
  expect(dispatch.dispatchExtraInstances.map(window => window.id)).toEqual(["grid-2"]);
});

it("sends no tree scroll state with a command", () => {
  const app = { id: "editor", controllerId: "bim-editor", windowKinds: [{ id: "plan", bodyKey: "plan" }], panelTabs: [] };
  const targetSession = { pluginId: "bim", instanceId: 1, app, viewState: { activeModeId: "edit", treeViewportRows: 40, treeWindows: [{ bodyKey: "library", nodeKey: "walls", open: true, offset: 0, rows: 12 }] } };
  const { baseDispatchViewState } = buildDispatchViewState({
    spawnedIdsRef: { current: [] }, extraWindowInstancesRef: { current: [] }, applyLeftoverInteractionView: () => {}, uiLocale: "en", uiTerminology: "native", identityRef: { current: null }, activeUtilityByWindowIdRef: { current: {} }, activeWindowIdRef: { current: "plan" }, mountedWindowIds: new Set(["plan"]), hostWindowId: "plan", targetSpawnedId: null, targetSession, action: { controllerId: "bim-editor", action: "armWall" }, spawnedWindows: null,
  } as never);
  expect(Object.keys(baseDispatchViewState).filter(key => key.startsWith("tree"))).toEqual([]);
  expect(baseDispatchViewState).toMatchObject({ activeModeId: "edit", locale: "en", windowInstances: [{ id: "plan", windowKindId: "plan" }] });
});


it("refreshes the replacement binding after an in-flight predecessor fails", async () => {
  const old = { id: "slot", pluginId: "xlsx", appId: "viewer", instanceId: 1, label: "Old", breadcrumb: [] };
  const replacement = { ...old, appId: "editor", instanceId: 2 };
  const slots = new Map<string, SpawnedRefreshSlotV1>();
  const calls: { owner: number; mode: string }[] = [];
  let rejectOld!: (reason: Error) => void;
  const pending = new Promise<void>((_, reject) => { rejectOld = reject; });
  const pass: Parameters<typeof coalesceSpawnedRefreshV1>[3] = async (owner, view) => {
    calls.push({ owner: owner.instanceId, mode: view.activeModeId ?? "" });
    if (owner.instanceId === 1) await pending;
  };
  const first = coalesceSpawnedRefreshV1(slots, old, { activeModeId: "view" } as never, pass);
  await Promise.resolve();
  const second = coalesceSpawnedRefreshV1(slots, replacement, { activeModeId: "edit" } as never, pass);
  expect(second).toBe(first);
  rejectOld(new Error("retired owner"));
  await second;
  expect(calls).toEqual([{ owner: 1, mode: "view" }, { owner: 2, mode: "edit" }]);
  expect(slots.size).toBe(0);
});


it("keeps explicit and keyboard mode transitions in the selected workspace", () => {
  const first = { id: "first", pluginId: "xlsx", appId: "editor", instanceId: 1 };
  const second = { ...first, id: "second", instanceId: 2 };
  const layout = { kind: "stack" as const, children: [{ kind: "window" as const, windowKindId: "grid" }] };
  const kinds = [{ id: "grid", bodyKey: "worksheet" }];
  const store = new SpawnedWorkspaceStoreV1();
  const initial = store.seed(first, { kind: "ephemeral", slotId: first.id }, layout, kinds, "view");
  store.seed(second, { kind: "ephemeral", slotId: second.id }, layout, kinds, "view");
  const changed = store.changeMode(first, initial.generation, "edit", layout, "grid");
  expect(changed.activeModeId).toBe("edit");
  expect(store.read(second)?.activeModeId).toBe("view");
  expect(spawnedProgramViewStateV1({ activeModeId: "home" }, { id: "editor", defaultModeId: "view" }, changed.activeModeId).activeModeId).toBe("edit");
  const next = stepModeIdV1(["view", "edit"], changed.activeModeId, 1);
  expect(next).toBe("view");
  expect(store.changeMode(first, changed.generation, next!, layout, "grid").activeModeId).toBe("view");
  expect(() => store.changeMode(first, initial.generation, "edit", layout, "grid")).toThrow("stale");
});

it("keeps app tools and stale press generations independent until retirement", () => {
  const cells = createToolRegistersV1();
  const live = new Set(toolCases.map(row => row.app));
  for (const row of toolCases) {
    if (row.retire) cells.retain(new Set([...live].filter(key => key !== row.app)));
    else cells.forApp(row.app).write(row.tool ?? null, row.expected ?? null);
    expect(cells.forApp(row.app).read()).toEqual({ value: row.value, generation: row.generation });
  }
});

describe("physical canvas tool choice", () => {
  for (const row of choiceCases) it(row.name, () => {
    const shell = {}, otherShell = {};
    noteAuthorUtilityV1(shell, row.window, row.sequence - 1);
    const release = nextCanvasInputOrderV1();
    noteAuthorUtilityV1(shell, row.sibling, row.sequence);
    toolChoiceForShellV1(shell).delivers(row.sequence, release);
    expect(utilityAnswerIsOvertakenV1(shell, row.window, row.sequence)).toBe(false);
    expect(utilityAnswerIsOvertakenV1(shell, row.sibling, row.sequence)).toBe(true);
    noteAuthorUtilityV1(shell, row.window, row.sequence + 1);
    expect(utilityAnswerIsOvertakenV1(shell, row.window, row.sequence)).toBe(true);
    expect(utilityAnswerIsOvertakenV1(otherShell, row.window, row.sequence)).toBe(false);
    expect(utilityAnswerIsOvertakenV1(shell, row.window, row.sequence + 2)).toBe(false);
    expect(resolveUtilityActivationV1(row.before, row.after, true)).toBe(row.after);
    expect(resolveUtilityActivationV1(row.siblingChoice, row.siblingChoice, true)).toBe(row.siblingChoice);
    expect(resolveUtilityActivationV1(row.after, row.after, true)).toBe(row.after);
    expect(resolveUtilityActivationV1(row.after, row.after)).toBeNull();
  });
});
