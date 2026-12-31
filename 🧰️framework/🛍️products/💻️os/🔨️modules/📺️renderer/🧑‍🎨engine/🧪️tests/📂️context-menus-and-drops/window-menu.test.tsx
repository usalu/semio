import { cleanup, fireEvent, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { AppDefinition } from "@semio-tech/framework";
import { createElement, type ReactNode } from "react";
import { WindowInstanceIdContext } from "../../🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { ShellContextMenuFallbackContext, useShellContextMenuFallback } from "../../🧱️elements/🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { useBuildShellContext } from "../../🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟢️build-shell-context/🟦️.tsx";
import { useWindowMenuActions } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/menu-actions.ts";
import fixture from "./window-menu.json";

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
});

const action = (id: string, staged = false) => ({ id, label: id, kind: staged ? "mutation" : "view", inPalette: true, args: staged ? [{ id: "size" }] : [] });
const kinds = new Map(fixture.windows.map(({ kind, action: verb }) => [kind, { id: kind, actions: [action(verb), action("resize", true)] }]));
const app = { id: "editor", controllerId: "editor.input", role: "editor", windowKinds: [...kinds.values()] } as unknown as AppDefinition;

function mount(active: string | null) {
  const root = document.createElement("div");
  root.dataset.shellId = "editor";
  document.body.append(root);
  const open = vi.fn(), dispatch = vi.fn(), onAction = vi.fn();
  const scope = { rootRef: { current: root } };
  const windows = new Map(fixture.windows.map(({ id, kind }) => [id, kinds.get(kind)!])) as unknown as ReadonlyMap<string, AppDefinition["windowKinds"][number]>;
  const mountedWindowOwnersRef = { current: new Map([...windows.keys()].map(id => [id, Symbol(id)])) };
  const hook = renderHook(({ activeWindowId, instanceId, role }) => {
    const windowMenu = useWindowMenuActions({ app: { ...app, role }, windows, focusedProgram: { pluginId: "tools", appId: app.id, instanceId, spawnedId: null }, mountedWindowOwnersRef, dispatch, onAction });
    return { windowMenu, ...useBuildShellContext({
      windowMenu, session: { app }, appLabelsOverlay: { actionLabels: {} }, activeWindowId, scope, dispatch, uiLocale: "en", keysByActionId: new Map(), hasOpenArtifactSurfaces: false, setShellContextMenu: open,
    } as unknown as Parameters<typeof useBuildShellContext>[0]) };
  }, { initialProps: { activeWindowId: active, instanceId: 1, role: app.role } });
  const click = (id: string | null, parent: HTMLElement = root) => {
    const target = document.createElement("div");
    if (id) target.dataset.surfaceWindowId = id;
    parent.append(target);
    fireEvent.contextMenu(target);
    return open.mock.lastCall?.[0].items ?? [];
  };
  return { ...hook, mountedWindowOwnersRef, root, open, dispatch, onAction, click };
}

it.each(fixture.cases)("resolves a menu from $source with $active focused", ({ active, source, expected }) => {
  const { click } = mount(active);
  const items = click(source);
  expect(items.flatMap((item: { id: string }) => item.id.startsWith("shell-menu.action.") ? [item.id.slice("shell-menu.action.".length)] : [])).toEqual(expected);
});

it("leaves sibling shells and the containing page alone", () => {
  const one = mount("tree"), two = mount("viewport");
  two.click(null);
  expect(two.open).toHaveBeenCalledOnce();
  expect(one.open).not.toHaveBeenCalled();
  one.click(null, document.body);
  expect(one.open).not.toHaveBeenCalled();
});

it("keeps a direct selection on the pane that opened the menu after focus moves", () => {
  const view = mount("tree");
  const items = view.click("viewport.2");
  view.rerender({ activeWindowId: "viewport", instanceId: 1, role: app.role });
  items[0].onSelect();
  expect(view.onAction).toHaveBeenCalledWith({ controllerId: app.controllerId, action: "orbit", provenance: { windowId: "viewport.2", origin: "user", causedBy: null } });
});

it.each(["context", "search"] as const)("opens a staged %s action on the full instance id", source => {
  const view = mount("tree");
  const windowId = "paint::preview.2";
  if (source === "context") view.click(windowId)[1].onSelect();
  else view.result.current.windowMenu.select(windowId, "resize", source);
  expect(view.dispatch.mock.calls.flat().slice(-3)).toEqual([
    { type: "SET_ACTIVE_WINDOW_ID", value: windowId },
    { type: "SET_ACTION_PANE_FOLDED", windowId, value: false },
    { type: "SET_ACTION_PANE_EXPANDED", windowId, value: "resize" },
  ]);
  expect(view.onAction).not.toHaveBeenCalled();
});

it.each(["remount", "replacement", "viewer"])("discards a stale staged entry after %s", reason => {
  const view = mount("viewport");
  const item = view.click("viewport.2")[1];
  if (reason === "remount") view.mountedWindowOwnersRef.current.set("viewport.2", Symbol());
  view.rerender({ activeWindowId: "tree", instanceId: reason === "replacement" ? 2 : 1, role: reason === "viewer" ? "viewer" : app.role });
  item.onSelect();
  expect(view.dispatch).not.toHaveBeenCalled();
  expect(view.onAction).not.toHaveBeenCalled();
});

it.each(["remount", "replacement"])("discards a stale direct entry after %s", reason => {
  const view = mount("viewport");
  const item = view.click("viewport.2")[0];
  if (reason === "remount") view.mountedWindowOwnersRef.current.set("viewport.2", Symbol());
  view.rerender({ activeWindowId: "tree", instanceId: reason === "replacement" ? 2 : 1, role: app.role });
  item.onSelect();
  expect(view.dispatch).not.toHaveBeenCalled();
  expect(view.onAction).not.toHaveBeenCalled();
});

it("binds a scene fallback to the enclosing window before focus moves", () => {
  const view = mount("tree");
  const fallback = renderHook(useShellContextMenuFallback, {
    wrapper: ({ children }: { children: ReactNode }) => createElement(ShellContextMenuFallbackContext.Provider, { value: view.result.current.buildShellContextMenuItems },
      createElement(WindowInstanceIdContext.Provider, { value: "viewport.2" }, children)),
  });
  const items = fallback.result.current!();
  expect(items[0]?.id).toBe("shell-menu.action.orbit");
  items[0]!.onSelect?.(new Event("select"));
  expect(view.onAction.mock.calls[0]?.[0].provenance.windowId).toBe("viewport.2");
});

it("leaves a nested shell's menu to its own root", () => {
  const outer = mount("tree"), inner = mount("viewport");
  outer.root.append(inner.root);
  inner.click("viewport");
  expect(inner.open).toHaveBeenCalledOnce();
  expect(outer.open).not.toHaveBeenCalled();
});
