// @vitest-environment jsdom
/** 🎯️ Exercises the live host admission and dispatch port. */
import { renderHook } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { ANCHORS } from "@semio-tech/ui-react";
import { usePanelPathsAndOverrideReveals } from "../🟦️.ts";

test("the host refuses missing windows and empty panel paths", () => {
  const port = { current: null as null | { admit: (command: any) => string | null; apply: (command: any) => void } };
  const dispatch = vi.fn();
  const anchors = Object.fromEntries(ANCHORS.map((anchor) => [anchor, []]));
  anchors["top-left"] = [{ kind: "branch", id: "root", children: [{ kind: "leaf", id: "tab" }] }] as never[];
  const panels = Object.fromEntries(ANCHORS.map((anchor) => [anchor, { path: [], visible: false }]));
  renderHook(() => usePanelPathsAndOverrideReveals({
    dock: { anchors }, panels, session: null, refreshHistorySnapshot: vi.fn(), focusedProgram: null,
    hostOverrideTabId: undefined, studioOverrideAnchor: undefined, mobile: false, mobilePanelPath: [], mobilePanelTabs: [],
    dispatch, toolRunPanelNode: null, focusedTimeTravel: null, scope: { rootRef: { current: null } },
    applyAgentShellCommandRef: port, captureDialogOrigin: vi.fn(), makeOwnedDialog: vi.fn(), liveDialogRef: { current: null },
    sessionRef: { current: null }, mountedWindowIdsRef: { current: new Set(["main"]) }, spawnedIdsRef: { current: [] }, spawnedAppsRef: { current: [] },
    spawnedWorkspacesRef: { current: { read: vi.fn(), replace: vi.fn() } },
  } as never));
  expect(port.current?.admit({ type: "focusWindow", windowId: "missing" })).toBe("Window not found");
  expect(port.current?.admit({ type: "setPanelPath", anchor: "left", path: [] })).toBe("Panel path not found");
  expect(port.current?.admit({ type: "setPanelPath", anchor: "left", path: ["wrong", "tab"] })).toBe("Panel path not found");
  expect(port.current?.admit({ type: "setPanelPath", anchor: "right", path: ["root", "tab"] })).toBe("Panel path not found");
  expect(port.current?.admit({ type: "setPanelPath", anchor: "left", path: ["root", "tab"] })).toBeNull();
  port.current?.apply({ type: "setPanelPath", anchor: "left", path: ["root", "tab"] });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_PANEL_PATH", anchor: "top-left", value: ["root", "tab"] });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_PANEL_VISIBLE", anchor: "top-left", value: true });
  expect(port.current?.admit({ type: "focusWindow", windowId: "main" })).toBeNull();
  port.current?.apply({ type: "focusWindow", windowId: "main" });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_ACTIVE_WINDOW_ID", value: "main" });
});

test("mobile projects the addressed dock tab and focuses an auxiliary window", () => {
  const port = { current: null as null | { admit: (command: any) => string | null; apply: (command: any) => void } };
  const dispatch = vi.fn();
  const entry = { id: "aux" };
  const workspace = { generation: 1, layout: {}, windows: [{ id: "detail" }], nextWindowOrdinal: 2 };
  const replace = vi.fn();
  const anchors = Object.fromEntries(ANCHORS.map((anchor) => [anchor, []]));
  anchors["top-left"] = [{ kind: "branch", id: "desktop", children: [{ kind: "leaf", id: "tab" }] }] as never[];
  const panels = Object.fromEntries(ANCHORS.map((anchor) => [anchor, { path: [], visible: false }]));
  renderHook(() => usePanelPathsAndOverrideReveals({
    dock: { anchors }, panels, session: null, refreshHistorySnapshot: vi.fn(), focusedProgram: null,
    hostOverrideTabId: undefined, studioOverrideAnchor: undefined, mobile: true, mobilePanelPath: [],
    mobilePanelTabs: [{ kind: "branch", id: "mobile", children: [{ kind: "leaf", id: "tab" }] }],
    dispatch, toolRunPanelNode: null, focusedTimeTravel: null, scope: { rootRef: { current: null } },
    applyAgentShellCommandRef: port, captureDialogOrigin: vi.fn(), makeOwnedDialog: vi.fn(), liveDialogRef: { current: null },
    sessionRef: { current: null }, mountedWindowIdsRef: { current: new Set(["aux::detail", "aux::missing"]) },
    spawnedIdsRef: { current: ["aux"] }, spawnedAppsRef: { current: [entry] },
    spawnedWorkspacesRef: { current: { read: () => workspace, replace } },
  } as never));
  const reveal = { type: "setPanelPath", anchor: "left", path: ["desktop", "tab"] };
  expect(port.current?.admit(reveal)).toBeNull();
  expect(port.current?.admit({ ...reveal, anchor: "right" })).toBe("Panel path not found");
  expect(port.current?.admit({ ...reveal, path: ["wrong", "tab"] })).toBe("Panel path not found");
  port.current?.apply(reveal);
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_MOBILE_PANEL_PATH", value: ["mobile", "tab"] });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_MOBILE_PANEL_VISIBLE", value: true });
  const focus = { type: "focusWindow", windowId: "aux::detail" };
  expect(port.current?.admit({ type: "focusWindow", windowId: "aux::missing" })).toBe("Window not found");
  expect(port.current?.admit(focus)).toBeNull();
  port.current?.apply(focus);
  expect(replace).toHaveBeenCalledWith(entry, 1, workspace.layout, "detail", 2);
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_ACTIVE_WINDOW_ID", value: "aux::detail" });
});
