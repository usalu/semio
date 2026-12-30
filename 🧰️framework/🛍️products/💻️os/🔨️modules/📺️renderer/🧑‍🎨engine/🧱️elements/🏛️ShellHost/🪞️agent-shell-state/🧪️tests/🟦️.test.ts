/** 🧪️ The React executor against the shell schema's reducer: for every committed shell fixture, the real shell reducers driven by `executeAgentShellCommandV1` project to the same `ShellState` the SSOT reducer computes, or refuse by name. */
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import retirement from "../../../🐚️Shell/🧪️tests/🧫️fixtures/🪟️pane-retirement.json";
import { describe, expect, test } from "vitest";
import { reduce, type ShellCommand, type ShellState } from "@semio-tech/framework/shell";
import { shellReducer, initialShellState } from "../../../🐚️Shell/🕹️shell-store/🟦️.ts";
import { AGENT_SHELL_HOST_OWNED_FAULT, agentSyncStatusV1, executeAgentShellCommandV1, projectShellStateV1, shellLayoutNodeV1, windowLayoutNodeV1, type AgentShellHostV1 } from "../🟦️.ts";

const fixtureDirectory = join(dirname(fileURLToPath(import.meta.url)), "../../../../../../🖥️shell/🧪️tests/🧫️fixtures");
const fixtures = readdirSync(fixtureDirectory).filter((name) => name.endsWith(".json")).map((name) => ({ name, ...(JSON.parse(readFileSync(join(fixtureDirectory, name), "utf8")) as { state: ShellState; command: ShellCommand }) }));

describe("observed windows", () => {
  test("every window on screen carries the instance that owns its selection", () => {
    const state = harness().observe();
    expect(state.observedWindows).toEqual([{ windowId: "editor", kind: "editor" }, { windowId: "note#2::viewport", kind: "viewport" }]);
    expect(state.selectionRoutesByWindow).toEqual({ editor: { instanceId: "7", ownerPluginId: "note" }, "note#2::viewport": { instanceId: "8", ownerPluginId: "cad" } });
  });
});

describe("shell layout conversion", () => {
  for (const fixture of fixtures) {
    const command = fixture.command;
    if (command.type !== "setShellLayout" || command.layout === null) continue;
    test(`${fixture.name} survives the store round trip`, () => {
      const stored = windowLayoutNodeV1(command.layout!, (windowId) => windowId);
      expect(stored).not.toBeNull();
      const projected = shellLayoutNodeV1(stored!);
      expect(windowLayoutNodeV1(projected, (windowId) => windowId)).toEqual(stored);
    });
  }
});

const storage = { get: () => null, set: () => {}, remove: () => {}, subscribe: () => () => {} };

const WINDOWS = [{ windowId: "editor", kind: "editor", instanceId: "7", ownerPluginId: "note" }, { windowId: "note#2::viewport", kind: "viewport", instanceId: "8", ownerPluginId: "cad" }];

const harness = () => {
  let store = initialShellState({ plugins: [], storage: storage as never, locale: "en" });
  const dispatch = (action: Parameters<typeof shellReducer>[1]) => {
    store = shellReducer(store, action);
  };
  let delay: number | null = null;
  const keybindings = () => Object.entries({ "os.redo": "mod+y", "os.undo": "mod+z", ...store.uiPrefs.uiKeybindingOverrides }).map(([controlId, keys]) => ({ controlId, keys }));
  const view = () => ({ store, layout: store.layout.shellLayout, openingPreferences: {}, storageScope: "memory" as const, windows: WINDOWS, operationRevealDelayMs: delay ?? undefined, keybindings: keybindings() });
  const calls: unknown[][] = [];
  const record = (...call: unknown[]) => (calls.push(call), true);
  const host: AgentShellHostV1 = {
    view,
    dispatch,
    hasWindow: () => true,
    windowKindIds: () => ["w1", "w2", "editor", "viewport"],
    focusWindow: (windowId) => (windowId !== null && !["w1", "w2", "editor", "viewport"].includes(windowId) ? false : (dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: windowId }), true)),
    setPanelPath: (anchor, path) => (dispatch({ type: "SET_PANEL_PATH", anchor, value: path }), true),
    writeUtility: (windowId, utilityId) => (dispatch({ type: "SET_ACTIVE_UTILITY", windowId, utilityId }), true),
    writeTool: (toolId) => (dispatch({ type: "SET_ACTIVE_TOOL", toolId }), true),
    openDialog: () => null,
    setExample: (value) => (dispatch({ type: "SET_ACTIVE_EXAMPLE_ID", value }), true),
    switchApp: () => true,
    uninstallPlugin: () => true,
    installPlugin: (pluginId) => record("install", pluginId),
    setPluginEnabled: (pluginId, enabled) => record("enable", pluginId, enabled),
    quarantinePlugin: (pluginId) => record("quarantine", pluginId),
    resolveConflict: (conflictId, accept) => record("resolve", conflictId, accept),
    closeInferencePort: (documentId) => record("close", documentId),
    setOpeningPreference: (role, dialectId) => record("opening", role, dialectId),
    commitPreference: (preference) => {
      if (preference.kind === "revealDelay") delay = preference.value;
      else if (preference.kind === "keybinding") {
        const { [preference.controlId]: _, ...others } = store.uiPrefs.uiKeybindingOverrides;
        dispatch({ type: "SET_UI_KEYBINDING_OVERRIDES", value: preference.keys === null ? others : { ...others, [preference.controlId]: preference.keys } });
      } else dispatch({ type: ({ locale: "SET_UI_LOCALE", theme: "SET_UI_THEME_ID", appearance: "SET_UI_APPEARANCE", layout: "SET_UI_LAYOUT", terminology: "SET_UI_TERMINOLOGY" } as const)[preference.kind], value: preference.value } as never);
      return true;
    },
    setExtraWindows: (value) => dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value }),
    setTutorial: (value) => (dispatch({ type: "SET_TUTORIAL", value }), true),
    notice: (message, kind) => dispatch({ type: "SET_TRANSIENT_NOTICE", value: { id: 1, message, kind: kind === "success" ? "info" : kind } }),
  };
  return { host, calls, observe: () => projectShellStateV1(view()) };
};

/** 🎯️ Commands whose whole effect is one store write, so both reducers must land on the same state from the same start. */
const AGREEING = ["stageActionArg", "resetActionArgs", "setActiveTool", "setActiveUtility", "setSearchOpen", "setFindOpen", "setPanelVisible", "setPanelSize", "setPanelPath", "setPanelPathMemory", "setTreeOpenState", "setMobilePanelPath", "setMobilePanelVisible", "setActiveExample", "setSyncBackboneUri", "setSyncCardKind", "setSyncDraftPath", "setMergePolicy", "setActionPaneFolded", "setActionPaneExpanded", "stageCommandArg", "resetCommandArgs", "setCommandExpanded", "setWindowTitle", "setUiLocale", "setUiThemeId", "setUiAppearance", "setSessionError", "focusWindow", "dismissTransientNotice", "autoStartIntroduction", "setUiLayout", "setUiTerminology", "setOperationRevealDelay", "setKeybinding", "resetKeybinding"];
const HOST_OWNED = ["setDocumentSyncStatus", "setDocumentInferencePort", "setConflicts", "setStorageScope"];

/** 🚦️ Host facts a person can change in the UI: the command reaches the owner of the fact. */
const ROUTED: readonly [ShellCommand, unknown[]][] = [
  [{ type: "registerLoadedPlugin", plugin: { pluginId: "cad", moduleUrl: "", label: null } }, ["install", "cad"]],
  [{ type: "setPluginStatus", pluginId: "cad", status: { kind: "collapsed" } }, ["enable", "cad", false]],
  [{ type: "setPluginSupervisorState", pluginId: "cad", state: { healthy: false, restartCount: 0, lastSignalMs: null } }, ["quarantine", "cad"]],
  [{ type: "setPluginSupervisorState", pluginId: "cad", state: { healthy: true, restartCount: 0, lastSignalMs: null } }, ["install", "cad"]],
  [{ type: "clearDocumentInferencePort", documentId: "doc-1" }, ["close", "doc-1"]],
  [{ type: "setOpeningPreference", role: "semio.note/editor", dialectId: "note note.editor" }, ["opening", "semio.note/editor", "note note.editor"]],
];

describe("executeAgentShellCommandV1 against the schema reducer", () => {
  const invalidOwners: ShellCommand[] = JSON.parse(readFileSync(join(fixtureDirectory, "../🧪️semio-tech-framework-os-shell-reduce/invalid-owners.json"), "utf8"));
  test.each(invalidOwners)("rejects an empty owner for $type without writing a draft", command => {
    const shell = harness();
    const before = shell.host.view().store;
    expect(reduce(shell.observe(), command, 0).ok).toBe(false);
    expect(executeAgentShellCommandV1(command, shell.host)).not.toBeNull();
    expect(shell.host.view().store).toBe(before);
  });

  for (const name of ["registers", "drafts", "expansion"]) {
    test(`replays ${name} through the mounted shell and the wire reducer`, () => {
      const steps: { command: ShellCommand }[] = JSON.parse(readFileSync(join(fixtureDirectory, "../🧪️semio-tech-framework-os-shell-reduce", `${name}.json`), "utf8"));
      const shell = harness();
      let expected = shell.observe();
      for (const { command } of steps) {
        const next = reduce(expected, command, 0);
        if (!next.ok) throw new Error(JSON.stringify(next.error));
        expected = next.state;
        expect(executeAgentShellCommandV1(command, shell.host)).toBeNull();
        const actual = shell.observe();
        expect({ ...actual, revision: expected.revision }).toEqual(expected);
        const before = shell.host.view().store;
        expect(executeAgentShellCommandV1(command, shell.host)).toBeNull();
        expect(shell.host.view().store).toBe(before);
      }
    });
  }

  for (const fixture of fixtures) {
    const { type } = fixture.command;
    if (AGREEING.includes(type))
      test(fixture.name, () => {
        const shell = harness();
        const expected = reduce(shell.observe(), fixture.command, 0);
        const fault = executeAgentShellCommandV1(fixture.command, shell.host);
        if (!expected.ok) return void expect(fault).not.toBeNull();
        expect(fault).toBeNull();
        const unwritten = { revision: 0, observedKeybindings: undefined, ...(type === "setUiLayout" ? {} : { uiLayout: undefined }), ...(type === "setUiTerminology" ? {} : { uiTerminology: undefined }) };
        expect({ ...shell.observe(), ...unwritten }).toEqual({ ...expected.state, ...unwritten });
      });
    if (HOST_OWNED.includes(type)) test(`${fixture.name} is refused`, () => expect(executeAgentShellCommandV1(fixture.command, harness().host)).toBe(AGENT_SHELL_HOST_OWNED_FAULT));
  }
});

describe("host facts a person can change", () => {
  for (const [command, call] of ROUTED)
    test(`${command.type} reaches its owner`, () => {
      const shell = harness();
      expect(executeAgentShellCommandV1(command, shell.host)).toBeNull();
      expect(shell.calls).toEqual([call]);
    });
});

/** 🤝️ The cases the WGPU executor runs too: same command, same fault, same observed fields. */
const shared = JSON.parse(readFileSync(join(fixtureDirectory, "../🧫️executor-cases/🔣️.json"), "utf8")) as { cases: readonly { name: string; command: ShellCommand; fault?: string; expect?: Record<string, unknown> }[] };

const at = (value: unknown, pointer: string): unknown => pointer.split("/").slice(1).reduce<unknown>((node, key) => (node as Record<string, unknown> | undefined)?.[key], value);

describe("shared executor cases", () => {
  const shell = harness();
  for (const entry of shared.cases)
    test(entry.name, () => {
      expect(executeAgentShellCommandV1(entry.command, shell.host)?.split(":")[0] ?? null).toBe(entry.fault ?? null);
      for (const [pointer, value] of Object.entries(entry.expect ?? {})) expect(at(shell.observe(), pointer)).toEqual(value);
    });
});

/** 🚦️ Backbone sync health in the shell schema's words. */
const own = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "🧫️fixtures/🔣️.json"), "utf8")) as { syncStatus: readonly { name: string; status: Parameters<typeof agentSyncStatusV1>[0]; expected: unknown }[] };

describe("sync status", () => {
  for (const entry of own.syncStatus) test(entry.name, () => expect(agentSyncStatusV1(entry.status)).toEqual(entry.expected));
});

describe("window-local drafts", () => {
  const staged = () => {
    const shell = harness();
    for (const draft of retirement.drafts) shell.host.dispatch({ type: "STAGE_ACTION_ARG", ...draft, argId: "name" });
    return shell;
  };

  test("projects window and action identifiers without splitting either one", () => {
    const { observe } = staged();
    const rows = observe().stagedActionArgs;
    for (const { windowId, actionId, value } of retirement.drafts) expect(rows[windowId]?.[actionId]).toEqual({ name: value });
  });

  test("closing a pane preserves app tools, command drafts and the other utility assignments", () => {
    const { host, observe } = staged();
    host.dispatch({ type: "SET_ACTIVE_TOOL", toolId: retirement.tool });
    host.dispatch({ type: "STAGE_COMMAND_ARG", commandId: retirement.command, argId: "name", value: "shared" });
    for (const { windowId } of retirement.drafts) host.dispatch({ type: "SET_ACTIVE_UTILITY", windowId, utilityId: retirement.utility });
    host.dispatch({ type: "WINDOWS_RETIRED", windowIds: [retirement.closing], programIds: [] });
    const state = observe();
    expect(state.activeToolId).toBe(retirement.tool);
    expect(state.stagedCommandArgs[retirement.command]).toEqual({ name: "shared" });
    for (const { windowId } of retirement.drafts) expect(state.activeUtilityByWindow[windowId]).toBe(windowId === retirement.closing ? undefined : retirement.utility);
  });

  test("closing a pane cannot discard a sibling draft or leave one for its successor", () => {
    const { host, observe } = staged();
    host.dispatch({ type: "WINDOWS_RETIRED", windowIds: [retirement.closing], programIds: [] });
    const rows = observe().stagedActionArgs;
    expect(rows[retirement.closing]).toBeUndefined();
    for (const { windowId, actionId, value } of retirement.drafts) {
      if (windowId !== retirement.closing) expect(rows[windowId]?.[actionId]).toEqual({ name: value });
    }
  });

  test("replacement expires the matching program only", () => {
    const { host, observe } = staged();
    host.dispatch({ type: "PROGRAM_INSTANCE_REPLACED", programId: retirement.replacement, replacedInstanceId: 7, liveWindowIds: ["main-2::view"] });
    const rows = observe().stagedActionArgs;
    expect(rows["main-2::view"]).toBeUndefined();
    expect(rows["main-2"]?.["view:rename"]).toEqual({ name: "closing" });
    expect(rows["💠::view"]?.["group::rename"]).toEqual({ name: "unicode" });
  });
});
