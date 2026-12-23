/** 🪝️ The port fills the shell's agent command slot: what the gateway asks for is either done on the live chrome or refused with its reason. */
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
  const session = { app: { dialogs: [{ id: "rename" }], windowKinds: [] } };
  const core = {
    dispatch, mobile, mobilePanelTabs: [], dock: { anchors }, shellState: {}, shellStateRef: { current: {} }, effectiveModeLayoutRef: { current: null }, openingPreferences: { defaults: [] }, controlKeybindings: new Map(),
    mountedWindowIdsRef: { current: new Set(["main"]) }, extraWindowInstancesRef: { current: [] }, spawnedIdsRef: { current: [] }, spawnedAppsRef: { current: [] }, spawnedWorkspacesRef: { current: {} },
    sessionRef: { current: session }, liveDialogRef: { current: null as unknown }, captureDialogOrigin: () => "origin", makeOwnedDialog: (dialogId: string) => ({ dialogId }),
    agentBridge: { publishShellState: vi.fn() }, dispatchResolveConflict: vi.fn(), applyAgentShellCommandRef: { current: null as null | { execute: (command: unknown, notice?: unknown, approved?: boolean) => unknown } },
    focusedApp: { controllerId: "note" }, activeWindowIdRef: { current: "main" }, onAction: vi.fn(),
  };
  render(createElement(function Port() {
    useAgentShellPortV1(core as never);
    return null;
  }));
  return { core, dispatch, execute: (command: unknown, notice?: unknown, approved?: boolean) => core.applyAgentShellCommandRef.current!.execute(command, notice, approved) };
};

test("a window that is not there and a panel path that is not there are refused", () => {
  const { execute, dispatch } = shell();
  expect(execute({ type: "focusWindow", windowId: "gone" })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(execute({ type: "setPanelPath", anchor: "top-left", path: ["root", "gone"] })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(dispatch).not.toHaveBeenCalled();
  expect(execute({ type: "focusWindow", windowId: "main" })).toBeNull();
  expect(execute({ type: "setPanelPath", anchor: "top-left", path: ["root", "tab"] })).toBeNull();
});

test("a tab the phone layout does not carry is refused on a phone", () => {
  const { execute, dispatch } = shell(true);
  expect(execute({ type: "setPanelPath", anchor: "top-left", path: ["root", "tab"] })).toBe(AGENT_SHELL_TARGET_FAULT);
  expect(dispatch).not.toHaveBeenCalled();
});

test("a declared dialog opens and an undeclared one is refused by name", () => {
  const { core, execute, dispatch } = shell();
  expect(execute({ type: "openDialog", dialogId: "nope", seedArgs: null })).toBe("dialog.unknown:nope");
  expect(dispatch).not.toHaveBeenCalled();
  expect(execute({ type: "openDialog", dialogId: "rename", seedArgs: null })).toBeNull();
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_DIALOG", value: { dialogId: "rename" } });
  expect(core.liveDialogRef.current).toEqual({ dialogId: "rename" });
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
