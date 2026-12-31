import { expect, test, vi } from "vitest";
import fixture from "./🔣️.json";
import { applyFocusWindowV1 } from "../../../../🎯️focus-window/application.ts";

test("focus opens a spawned window when no default layout is declared", () => {
  const replace = vi.fn(), dispatch = vi.fn(), notice = vi.fn();
  const app = { id: fixture.entry.appId, windowKinds: fixture.kinds, namedLayouts: [] };
  const core = {
    scope: { rootRef: { current: null } },
    shellStateRef: { current: { uiPrefs: { uiLayout: "desktop" }, windowUi: { appLabelsOverlay: {} } } },
    uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "native" }, measuredDevice: "desktop",
    panel: { spawnedApps: [fixture.entry] }, loadedPlugins: [{ handle: { pluginId: fixture.entry.pluginId }, manifest: { apps: [app] } }],
    spawnedWorkspacesRef: { current: { read: () => fixture.workspace, replace } }, showTransientNoticeRef: { current: notice }, dispatch,
  };
  const args = { core, session: {}, spawnedId: fixture.entry.id, windowKindId: fixture.requested, fallback: undefined } as unknown as Parameters<typeof applyFocusWindowV1>[0];
  expect(applyFocusWindowV1(args)).toEqual({ outcome: "opened", windowId: "guest::second", guestWindowId: "second", windowKindId: "second" });
  expect(replace).toHaveBeenCalledOnce();
  expect(replace.mock.calls[0]![2]).toMatchObject({ kind: "split", axis: "horizontal", children: [{ kind: "stack" }, { kind: "stack", children: [{ windowKindId: "second" }] }] });
  expect(dispatch).toHaveBeenCalledTimes(2);
});

test("unresolved spawned workspaces refuse before dispatch", () => {
  const dispatch = vi.fn();
  const core = { shellStateRef: { current: { uiPrefs: { uiLayout: "desktop" } } }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "native" }, measuredDevice: "desktop", panel: { spawnedApps: [] }, loadedPlugins: [], spawnedWorkspacesRef: { current: { read: () => undefined } }, dispatch };
  const args = { core, session: {}, spawnedId: fixture.entry.id, windowKindId: fixture.requested, fallback: undefined } as unknown as Parameters<typeof applyFocusWindowV1>[0];
  expect(applyFocusWindowV1(args)).toMatchObject({ outcome: "refused", reason: "view-state-unresolved", notified: false });
  expect(dispatch).not.toHaveBeenCalled();
});

test("an already mounted spawned window is raised without resolving a new layout", () => {
  const replace = vi.fn(), dispatch = vi.fn();
  const app = { id: fixture.entry.appId, windowKinds: fixture.kinds, namedLayouts: [] };
  const core = {
    scope: { rootRef: { current: null } },
    shellStateRef: { current: { uiPrefs: { uiLayout: "desktop" } } }, uiLocaleRef: { current: "en" }, uiTerminologyRef: { current: "native" }, measuredDevice: "desktop",
    panel: { spawnedApps: [fixture.entry] }, loadedPlugins: [{ handle: { pluginId: fixture.entry.pluginId }, manifest: { apps: [app] } }],
    spawnedWorkspacesRef: { current: { read: () => fixture.workspace, replace } }, showTransientNoticeRef: { current: vi.fn() }, dispatch,
  };
  const args = { core, session: {}, spawnedId: fixture.entry.id, windowKindId: "first", fallback: undefined } as unknown as Parameters<typeof applyFocusWindowV1>[0];
  expect(applyFocusWindowV1(args)).toMatchObject({ outcome: "raised", guestWindowId: "first" });
  expect(replace.mock.calls[0]![2]).toEqual(fixture.workspace.layout);
});
