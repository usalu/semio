/** 🪝️ The port fills the shell's agent command slot: what the gateway asks for is either done on the live chrome or refused with its reason. */
import { initialShellState } from "../../../🐚️Shell/🕹️shell-store/🟦️.ts";
import type { ShellState } from "@semio-tech/framework/shell";
import { buildOsCommands, resolveCommands } from "../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import targets from "./editor-targets.json";
import { createElement } from "react";
import { render } from "@semio-tech/ui-react/test";
import { expect, test, vi } from "vitest";
import { ANCHORS } from "@semio-tech/ui-react";
import { useAgentShellPortV1 } from "../🪝️port/🟦️.ts";
import { AGENT_SHELL_TARGET_FAULT } from "../🟦️.ts";
import { noteShellInputCauseV1, refusesAgentReplacementV1 } from "../../🚧️agent-replacement-guard/🟦️.ts";

const shell = (mobile = false) => {
  const anchors = Object.fromEntries(ANCHORS.map((anchor) => [anchor, []])) as Record<string, unknown[]>;
  anchors["top-left"] = [{ kind: "branch", id: "root", children: [{ kind: "leaf", id: "tab" }] }];
  const dispatch = vi.fn();
  const rootRef = { current: null as HTMLDivElement | null };
  const editor = (id: string, tool: string, utility: string, action: string, arg: string) => ({
    id, controllerId: "note", dialogs: [{ id: "rename" }], tools: [{ id: tool }], utilities: [{ id: utility }],
    windowKinds: [{ id: "main", utilities: [utility], actions: [{ id: action, inPalette: true, args: [{ id: arg }] }, { id: "history", kind: "history", inPalette: true, args: [] }] }, { id: "closed" }],
  });
  const session = { app: editor("page", "draw", "inspect", "rename", "name"), pluginId: "note", instanceId: 1 };
  const spawned = { id: "other", pluginId: "cad", appId: "model", instanceId: 2 };
  const core = {
    mountedWindowOwnersRef: { current: new Map([["main", Symbol("main")], ["other::main", Symbol("hosted")]]) },
    scope: { rootRef }, dispatch, mobile, mobilePanelTabs: [], dock: { anchors }, shellState: {}, shellStateRef: { current: {} }, effectiveModeLayoutRef: { current: null }, openingPreferences: { defaults: [] }, controlKeybindings: new Map(),
    mountedWindowIdsRef: { current: new Set(["main", "other::main"]) }, extraWindowInstancesRef: { current: [{ id: "copy", windowKindId: "main" }] }, spawnedIdsRef: { current: [spawned.id] }, spawnedAppsRef: { current: [spawned] },
    spawnedWorkspacesRef: { current: { read: () => ({ windows: [{ id: "main", windowKindId: "main" }] }) } },
    loadedPlugins: [{ handle: { pluginId: "cad" }, manifest: { apps: [editor("model", "measure", "orbit", "rotate", "angle")] } }],
    resolvedCommands: [
      { address: { owner: { app: { pluginId: "note", appId: "page" } }, commandId: "export" }, definition: { inPalette: true, args: [{ id: "format" }] } },
      ...resolveCommands(buildOsCommands([], ["native"], false), null, null, ""),
    ],
    writeToolRegister: vi.fn(() => ({ kind: "written" })), writeUtilityRegister: vi.fn(() => ({ kind: "written" })),
    sessionRef: { current: session },
    captureDialogOrigin: (owner: { readonly pluginId: string; readonly instanceId: number; readonly app: { readonly id: string; readonly controllerId: string } } | null) =>
      owner && { pluginId: owner.pluginId, appId: owner.app.id, sessionInstanceId: owner.instanceId, controllerId: owner.app.controllerId, document: null },
    makeOwnedDialog: vi.fn((dialogId: string) => ({ dialogId })),
    agentBridge: { publishShellState: vi.fn() }, dispatchResolveConflict: vi.fn(), applyAgentShellCommandRef: { current: null as null | { observe: () => ShellState; execute: (command: unknown, notice?: unknown, approved?: boolean) => unknown } },
    focusedApp: session.app, activeWindowIdRef: { current: "main" }, onAction: vi.fn(),
  };
  render(createElement(function Port() {
    useAgentShellPortV1(core as never);
    return createElement("div", { ref: rootRef, "data-shell-id": "test-shell" },
      createElement("section", { "data-slot": "mode-dock-stack" },
        createElement("div", { "data-slot": "mode-dock-tab", "data-window-id": "main", "data-stack-active": "true" }),
        createElement("div", { role: "tabpanel", "data-dock-window-host": "", tabIndex: 0 },
          createElement("input", { "aria-label": "Main input" }))));
  }));
  return { core, dispatch, execute: (command: unknown, notice?: unknown, approved?: boolean) => core.applyAgentShellCommandRef.current!.execute(command, notice, approved) };
};

test("a window that is not there and a panel path that is not there are refused", () => {
  const { execute, dispatch, core } = shell();
  expect(execute({ type: "focusWindow", windowId: "gone" })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(execute({ type: "setPanelPath", anchor: "top-left", path: ["root", "gone"] })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(dispatch).not.toHaveBeenCalled();
  expect(execute({ type: "focusWindow", windowId: "main" })).toBeNull();
  expect(document.activeElement).toBe(core.scope.rootRef.current?.querySelector("input"));
  expect(execute({ type: "setPanelPath", anchor: "top-left", path: ["root", "tab"] })).toBeNull();
});

test("a tab the phone layout does not carry is refused on a phone", () => {
  const { execute, dispatch } = shell(true);
  expect(execute({ type: "setPanelPath", anchor: "top-left", path: ["root", "tab"] })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(dispatch).not.toHaveBeenCalled();
});

test("a declared dialog opens and an undeclared one is refused by name", () => {
  const { execute, dispatch } = shell();
  expect(execute({ type: "openDialog", dialogId: "nope", seedArgs: null })).toBe("dialog.unknown:nope");
  expect(dispatch).not.toHaveBeenCalled();
  expect(execute({ type: "openDialog", dialogId: "rename", seedArgs: null })).toBeNull();
  expect(dispatch).toHaveBeenCalledWith({ type: "OPEN_DIALOG", value: { dialogId: "rename" } });
});

test("opens a dialog on the focused hosted app and captures its window mount", () => {
  const { core, execute } = shell();
  core.activeWindowIdRef.current = "other::main";
  expect(execute({ type: "openDialog", dialogId: "rename", seedArgs: { label: "Terrain" } })).toBeNull();
  expect(core.makeOwnedDialog).toHaveBeenCalledWith(
    "rename",
    expect.objectContaining({ pluginId: "note", sessionInstanceId: 1 }),
    { label: "Terrain" },
    { origin: expect.objectContaining({ pluginId: "cad", appId: "model", sessionInstanceId: 2 }), spawnedId: "other" },
    { id: "other::main", mount: core.mountedWindowOwnersRef.current.get("other::main") },
  );
});

test("a listed conflict is resolved as accepted or discarded and an unlisted one is refused", () => {
  const { core, execute } = shell();
  core.shellStateRef.current = { merge: { conflicts: [{ id: "conflict-1", messages: [] }] } };
  expect(execute({ type: "resolveConflict", conflictId: "gone", accept: true })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(core.dispatchResolveConflict).not.toHaveBeenCalled();
  expect(execute({ type: "resolveConflict", conflictId: "conflict-1", accept: true })).toBeNull();
  expect(execute({ type: "resolveConflict", conflictId: "conflict-1", accept: false })).toBeNull();
  expect(core.dispatchResolveConflict.mock.calls).toEqual([["conflict-1", "accept"], ["conflict-1", "discard"]]);
});

test("an example that replaces the document is refused for an approval and runs once a person approved it", async () => {
  const { core, execute } = shell();
  const held: boolean[] = [];
  core.onAction.mockImplementation(async (action: { args: object }) => {
    const inputSeq = 9_000 + held.length;
    noteShellInputCauseV1({ inputSeq, origin: "agent", causedBy: null }, action.args);
    await Promise.resolve();
    held.push(refusesAgentReplacementV1("note", 1, inputSeq, undefined, [{ loadDocument: {} }]));
    return { kind: "applied", inputSeq };
  });
  const command = { type: "setActiveExample", exampleId: "tower" };
  expect(await execute(command)).toMatch(/^approval\.required:/u);
  expect(await execute(command, undefined, true)).toBeNull();
  expect(held).toEqual([true, false]);
});

test.each(targets)("checks editor target %j before writing", ({ allowed, ...command }) => {
  const { core, dispatch, execute } = shell();
  expect(execute(command)).toBe(allowed ? null : AGENT_SHELL_TARGET_FAULT);
  const writes = [dispatch, core.writeToolRegister, core.writeUtilityRegister].map(fn => fn.mock.calls.length);
  expect(writes.reduce((sum, count) => sum + count, 0)).toBe(Number(allowed));
});

test("observed routes and admitted utility writes follow the same live windows", () => {
  const { core, execute } = shell();
  core.shellStateRef.current = initialShellState({ plugins: [], storage: { get: () => null } as never, locale: "en" });
  const observe = () => core.applyAgentShellCommandRef.current!.observe();
  expect(observe().observedWindows).toEqual([{ windowId: "main", kind: "main" }, { windowId: "other::main", kind: "main" }]);
  core.mountedWindowIdsRef.current = new Set(["copy"]);
  expect(observe().selectionRoutesByWindow).toEqual({ copy: { instanceId: "1", ownerPluginId: "note" } });
  expect(execute({ type: "setActiveUtility", windowId: "other::main", utilityId: "orbit" })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(execute({ type: "setActiveUtility", windowId: "copy", utilityId: "inspect" })).toBeNull();
  expect(core.writeUtilityRegister.mock.calls).toEqual([["copy", "inspect", null]]);
});

test("app focus changes tool ownership without moving a window utility", () => {
  const { core, execute } = shell();
  core.focusedApp = core.loadedPlugins[0]!.manifest.apps[0]!;
  core.activeWindowIdRef.current = "other::main";
  expect(execute({ type: "setActiveTool", toolId: "draw" })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(execute({ type: "setActiveTool", toolId: "measure" })).toBeNull();
  expect(execute({ type: "setActiveUtility", windowId: "main", utilityId: "inspect" })).toBeNull();
  expect(core.writeToolRegister.mock.calls).toEqual([["measure", null]]);
  expect(core.writeUtilityRegister.mock.calls).toEqual([["main", "inspect", null]]);
});
