// @vitest-environment jsdom
/** 🪟️ Primary browser-actor intents use the surface identity of both base and additional windows. */
import { renderHook } from "@testing-library/react";
import { Children, isValidElement, type ComponentProps, type ReactNode } from "react";
import { expect, it, vi } from "vitest";
import { InterpretedUiNode } from "../../../../🗣️Interpreter/🟦️.tsx";
import { EMPTY_APP_LABELS_OVERLAY } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { createToolRegistersV1, createVersionedRegisterV1 } from "../../../🎯️input-ledger/🟦️.ts";
import search from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧫️fixtures/window-search.json";
import gestures from "./gesture.json";
import { useModeWindows } from "../🟦️.tsx";

type ModeWindowsPorts = Parameters<typeof useModeWindows>[0];
type WindowIntent = ComponentProps<typeof InterpretedUiNode>["onIntent"];

function findWindowIntent(children: ReactNode): WindowIntent | undefined {
  for (const child of Children.toArray(children)) {
    if (!isValidElement<ComponentProps<typeof InterpretedUiNode> & { children?: ReactNode }>(child)) continue;
    if (child.type === InterpretedUiNode) return child.props.onIntent;
    const intent = findWindowIntent(child.props.children);
    if (intent) return intent;
  }
  return undefined;
}

function harness() {
  const store = { getState: () => ({ root: null }) };
  const actor = { sessionInstanceId: 7, windows: new Map([["main", store], ["secondary", store]]) };
  const actorIntent = vi.fn();
  const shellIntent = vi.fn();
  const ports = {
    scope: { rootRef: { current: null } }, toolRegisters: createToolRegistersV1(), utilityRegisterCell: () => createVersionedRegisterV1(null),
    openDocumentSessionsRef: { current: new Map() }, loadedPlugins: [], localPrograms: [], hostMode: false,
    appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en",
    session: { pluginId: "puzzle", instanceId: 7, app: {
      id: "puzzle5d", controllerId: "puzzle", modes: [{ id: "edit", tools: [], commands: [] }], actions: [], utilities: [],
      windowKinds: [{ id: "main", label: "Main", bodyKey: "main", surfaceKind: "world3d", options: { engagement: { kind: "none" } } }],
    } },
    activeUtilityByWindowId: {}, actionPaneExpandedByWindowId: {}, actionPaneStagedArgsByKey: {}, actionPaneFoldedByWindowId: {},
    windowMeasuresByWindowId: {}, windowEngagementsByWindowId: {}, windowIconsById: {}, windowTitlesById: {}, windowUiByWindowId: {},
    focusedModeId: "edit", searchWindows: new Map(), commandSearchItems: [],
    extraWindowInstances: [{ id: "secondary", windowKindId: "main", title: "Secondary" }],
    utilityGenerationFor: () => 0, windowTreeContext: () => null,
    currentBrowserActorUi: actor, currentDocumentRuntimeKey: "puzzle:runtime", onBrowserActorIntent: actorIntent, onIntentStable: shellIntent,
  } as unknown as ModeWindowsPorts;
  return { ports, actor, actorIntent, shellIntent };
}

it("routes an additional primary window through the browser actor using its instance ID", async () => {
  const { ports, actor, actorIntent, shellIntent } = harness();
  const { result } = renderHook(() => useModeWindows(ports));
  const secondary = result.current.modeWindows.find((window) => window.id === "secondary");
  expect(secondary).toBeDefined();
  const dispatchIntent = findWindowIntent(secondary?.children);
  expect(dispatchIntent).toBeTypeOf("function");
  const intent = { trigger: "activate", action: { scope: "app", name: "deleteSelection", version: 1 }, args: null } as Parameters<WindowIntent>[0];
  await dispatchIntent?.(intent);
  expect(actorIntent).toHaveBeenCalledExactlyOnceWith("puzzle:runtime", actor, "secondary", intent);
  expect(shellIntent).not.toHaveBeenCalled();
});

for (const spawned of [false, true]) it.each(gestures)(`routes ${spawned ? "spawned" : "primary"} blur for $tool, $utility and session $session`, row => {
  const { ports } = harness();
  const id = spawned ? "child::main" : "main";
  const send = vi.fn();
  const engagements = row.session ? { [id]: { sessionActive: true } } : {};
  const registers = createToolRegistersV1();
  const toolKey = (child: boolean) => (child ? "child" : "")+"|puzzle:puzzle5d:7";
  const utility = createVersionedRegisterV1<string | null>(null);
  const view = {
    ...ports, hostMode: spawned, toolRegisters: registers, utilityRegisterCell: () => utility,
    windowEngagementsByWindowId: engagements, spawnedWindowEngagements: engagements, spawnedWindowFaults: {}, spawnedWindowMeasures: {}, spawnedWindowActivityByWindowId: {},
    activeSpawnedApp: spawned ? { ...ports.session!.app, breadcrumb: [], defaultLayout: { windows: [] } } : null,
    activeSpawnedEntry: spawned ? { id: "child", appId: "puzzle5d", pluginId: "puzzle", instanceId: 7 } : null,
    focusedSpawnedId: spawned ? "child" : null, world3dWindowViewRegistry: { scope: () => ({}) },
    spawnedWorkspacesRef: { current: { read: () => ({ windows: [{ id: "main", windowKindId: "main", bodyKey: "main" }] }) } },
    onActionStable: send,
  } as unknown as ModeWindowsPorts;
  const { result } = renderHook(() => useModeWindows(view));
  const child = result.current.modeWindows.find(window => window.id === id)?.children;
  if (!isValidElement<{ onBlur(event: unknown): void }>(child)) throw new Error("Missing editor surface");
  registers.forApp(toolKey(spawned)).write(row.tool, null);
  registers.forApp(toolKey(!spawned)).write(row.otherTool ?? null, null);
  utility.write(row.utility, null);
  child.props.onBlur({ currentTarget: document.createElement("div"), relatedTarget: null });
  expect(send).toHaveBeenCalledTimes(Number(row.blur));
  if (row.blur) expect(send.mock.calls[0]?.[0].args).toMatchObject({ windowId: id, kind: "blur" });
});

it.each([false, true])("retires a peer tool with its mode and preserves its owner, spawned %s", spawned => {
  const { ports } = harness();
  const app = ports.session!.app;
  const dispatch = vi.fn(), send = vi.fn();
  const main = spawned ? "child::main" : "main";
  const secondary = spawned ? "child::secondary" : "secondary";
  const windows = new Map([main, secondary].map(id => [id, app.windowKinds[0]!]));
  const editor = { ...app, modes: search.modes, tools: search.tools.map(({ value, label }) => ({ id: value, label })) };
  const engagements = {
    [main]: { input: { id: "find" } },
    [secondary]: { possibleEngagements: search.mixed.map(({ id, label }) => ({ id, label, action: { controllerId: "puzzle", action: id } })) },
  };
  const view = {
    ...ports, dispatch, onActionStable: send, searchWindows: windows, hostMode: spawned,
    session: { ...ports.session, app: spawned ? app : editor },
    windowEngagementsByWindowId: spawned ? {} : engagements,
    spawnedWindowEngagements: spawned ? engagements : {}, spawnedWindowFaults: {}, spawnedWindowMeasures: {}, spawnedWindowActivityByWindowId: {},
    activeSpawnedApp: spawned ? { ...editor, breadcrumb: [], defaultLayout: { windows: [] } } : null,
    activeSpawnedEntry: spawned ? { id: "child", appId: app.id, pluginId: "puzzle", instanceId: 7 } : null,
    focusedSpawnedId: spawned ? "child" : null, world3dWindowViewRegistry: { scope: () => ({}) },
    spawnedWorkspacesRef: { current: { read: () => ({ windows: ["main", "secondary"].map(id => ({ id, windowKindId: "main", bodyKey: id })) }) } },
  } as unknown as ModeWindowsPorts;
  const busy = { ...engagements, [secondary]: { ...engagements[secondary], sessionActive: search.sessionTransition.sessionActive } };
  const { result, rerender, unmount } = renderHook(({ focusedModeId, active }) => useModeWindows({
    ...view, focusedModeId,
    ...(active ? spawned ? { spawnedWindowEngagements: busy } : { windowEngagementsByWindowId: busy } : {}),
  } as ModeWindowsPorts), { initialProps: { focusedModeId: "edit", active: false } });
  const rows = () => result.current.modeWindows.find(window => window.id === main)?.search?.possibles ?? [];
  expect(rows().map(row => row.id)).toEqual(["tool.axis"]);
  const select = rows()[0]!.onSelect!;
  select();
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_ACTIVE_WINDOW_ID", value: secondary });
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ action: "axis", provenance: expect.objectContaining({ windowId: secondary }) }));
  rerender({ focusedModeId: search.sessionTransition.mode, active: true });
  expect(rows()).toEqual(search.sessionTransition.peerTools);
  select();
  expect(send).toHaveBeenCalledTimes(1 + search.sessionTransition.staleActivations);
  rerender({ focusedModeId: "view", active: false });
  expect(rows()).toEqual([]);
  select();
  rerender({ focusedModeId: "edit", active: false });
  select();
  const current = rows()[0]!.onSelect!;
  current();
  unmount();
  current();
  expect(dispatch).toHaveBeenCalledTimes(2);
  expect(send).toHaveBeenCalledTimes(2);
});
