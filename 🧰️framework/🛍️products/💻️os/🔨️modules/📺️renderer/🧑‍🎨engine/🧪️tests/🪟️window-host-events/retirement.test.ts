import { createWindowMountRegistryV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts";
/** 🧹️ The canvas close boundary delivers one event to the still-mounted pane. */
import { renderHook } from "@testing-library/react";
import { Mode } from "@semio-tech/ui-react";
import { HOST_EVENT_ACTION_ID } from "@semio-tech/framework";
import { isValidElement, type ReactNode } from "react";
import { expect, test, vi } from "vitest";
import fixture from "./retirement.json";
import { useCanvas } from "../../🧱️elements/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx";
import { useAgentShellPortV1 } from "../../🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🪝️port/🟦️.ts";
import type { ShellCommand } from "@semio-tech/framework/shell";

vi.mock("@semio-tech/ui-react", async importOriginal => {
  const ui = await importOriginal<typeof import("@semio-tech/ui-react")>();
  const rootRef = { current: null };
  return { ...ui, useShellScope: () => ({ rootRef }) };
});

type Close = (id: string) => Promise<boolean>;
function closeFrom(node: ReactNode): Close | undefined {
  if (Array.isArray(node)) return node.map(closeFrom).find(Boolean);
  if (!isValidElement<{ children?: ReactNode; onWindowClose?: Close }>(node)) return undefined;
  return node.type === Mode ? node.props.onWindowClose : closeFrom(node.props.children);
}

test("retires the exact closing pane before clearing its registers", async () => {
  const ref = <T>(current: T) => ({ current });
  const session = { pluginId: "draw", app: { id: "edit", controllerId: "draw", modes: [{ id: "edit", label: "Edit" }] }, instanceId: 1, viewState: {} };
  const effectiveModeLayout = { kind: "stack", children: fixture.windows.map(instanceId => ({ kind: "window", windowKindId: "canvas", instanceId })) };
  const mountedWindowOwnersRef = createWindowMountRegistryV1();
  mountedWindowOwnersRef.reconcile(new Set(fixture.windows));
  const events: unknown[] = [];
  const onAction = vi.fn(async (action: unknown) => { events.push(action); });
  const dispatch = vi.fn((action: { type: string }) => { events.push(action.type); });
  const args = {
    hostMode: false, initialExampleReady: true, uiLocale: "en", uiTerminology: "native",
    session, sessionRef: ref(session), effectiveModeLayout, effectiveModeLayoutRef: ref(effectiveModeLayout),
    activeWindowId: fixture.windows[0], loadedPlugins: [], pluginSupervisorById: {}, appLabelsOverlay: { modeLabels: {} },
    shellState: { sync: { syncStatusByDocumentId: {} } }, mountedWindowOwnersRef, openDocumentSessionsRef: ref(new Map()), currentDocumentRuntimeKey: null,
    extraWindowInstancesRef: ref([{ id: fixture.windows[1], windowKindId: "canvas" }]), world3dWindowViewRegistry: { retireWindow: vi.fn() },
    noteShellCommand: vi.fn(async () => {}), onAction, dispatch,
  };
  const { result } = renderHook(() => useCanvas(args as never));
  const close = closeFrom(result.current.canvas);
  expect(close).toBeDefined();
  for (const step of fixture.steps) expect.soft(await close!(step.windowId)).toBe(step.accepted);
  expect(onAction).toHaveBeenCalledOnce();
  expect(events.slice(0, 2)).toEqual([
    { controllerId: "draw", action: HOST_EVENT_ACTION_ID, args: { windowId: fixture.windows[1], kind: fixture.kind } },
    "WINDOWS_RETIRED",
  ]);
});

test.each([false, true])("agent removal waits for the mounted owner and refuses a changed binding (%s)", async changed => {
  const ref = <T>(current: T) => ({ current });
  const session = { pluginId: "draw", app: { id: "edit", controllerId: "draw", windowKinds: [{ id: "canvas", bodyKey: "body" }] }, instanceId: 1, viewState: {} };
  const id = fixture.windows[1]!;
  const previous = [{ id, windowKindId: "canvas" }];
  const dispatch = vi.fn();
  const applyAgentShellCommandRef = ref<{ execute(command: ShellCommand): unknown } | null>(null);
  const extraWindowInstancesRef = ref(previous);
  const sessionRef = ref(session);
  let deliver!: () => void;
  const event = new Promise<void>(resolve => { deliver = resolve; });
  const onActionStable = vi.fn(() => event);
  const core = {
    shellState: {}, shellStateRef: ref({}), effectiveModeLayoutRef: ref(null), openingPreferences: { defaults: [] },
    controlKeybindings: new Map(), mountedWindowIdsRef: ref(new Set(fixture.windows)), spawnedAppsRef: ref([]), spawnedWorkspacesRef: ref({}), spawnedIdsRef: ref([]),
    agentBridge: { publishShellState: vi.fn() }, refreshUi: vi.fn(async () => {}), dispatch, onActionStable,
    extraWindowInstancesRef, sessionRef, applyAgentShellCommandRef,
  };
  renderHook(() => useAgentShellPortV1(core as never));
  const result = applyAgentShellCommandRef.current!.execute({ type: "setExtraWindows", windows: [] });
  expect(onActionStable).toHaveBeenCalledWith({ controllerId: "draw", action: HOST_EVENT_ACTION_ID, args: { windowId: id, kind: fixture.kind } });
  expect(extraWindowInstancesRef.current).toBe(previous);
  if (changed) sessionRef.current = { ...session, instanceId: 2 };
  deliver();
  if (changed) {
    expect(await result).toEqual(expect.any(String));
    expect(extraWindowInstancesRef.current).toBe(previous);
    expect(dispatch).not.toHaveBeenCalled();
  } else {
    expect(await result).toBeNull();
    expect(extraWindowInstancesRef.current).toEqual([]);
    expect(dispatch.mock.calls[0]?.[0]).toEqual({ type: "WINDOWS_RETIRED", windowIds: [id], programIds: [] });
  }
});
