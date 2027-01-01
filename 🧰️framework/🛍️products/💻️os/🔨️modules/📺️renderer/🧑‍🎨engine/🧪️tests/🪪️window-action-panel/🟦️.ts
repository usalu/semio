/** 🪪 Window action panel staging and the palette redirect and keybinding rule. */
import set from "lodash/set";
import initialActionPolicy from "./🔣️.json";
import utilityActionPolicy from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🧰️utility-action-policy/🔣️.json";
import utilityAssignmentCases from "../../🧱️elements/🐚️Shell/🧰️utility-assignment/🧪️tests/🧫️fixtures/🔣️.json";
import { manifestUtilitiesInitialFixture as initialWindowUtilityCases } from "@semio-tech/framework-manifest/testing/fixtures";
import { resolveUtilityActivationV1 as resolveAssignmentPress } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { createElement, useState, type ReactElement } from "react";
import { parseResolvedPluginViewState, windowViewContext } from "@semio-tech/framework-manifest/view-state-and-public-invocation";
import Ajv2020 from "ajv/dist/2020";
import chordKeyTokensFixture from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/⌨️chord-key-tokens.json";
import clipboardOrder from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-order.json";
import clipboardCommand from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-command.json";
import { cleanup, fireEvent } from "@semio-tech/ui-react/test";
import { renderInShell } from "../🐚️render-in-shell/🟦️.tsx";
import { afterEach, describe, expect, it, vi } from "vitest";
import { actionSemanticsForKind, type ActionDefinition, type AppDefinition, type AppWindowKindDefinition, createMemoryStoragePort } from "@semio-tech/framework";
import { decodePackValue, encodePackValue, packUInt } from "@semio-tech/framework/packs";
import { performInvocation, pasteArgumentsWithIntegerCarriers } from "../../🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts";
import { buildActiveUtilityByWindowId, initialShellState, actionStageKey, actionRequiresStagedForm, resolveKeybindingIntent, WindowActionPane, type ResolvedActionArgDef, type ResolvedActionDefinition, shellReducer } from "../../🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx";
import { inputActionWindowV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { useSearchItems } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx";
import { useWindowMenuActions } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/menu-actions.ts";
import { EMPTY_APP_LABELS_OVERLAY } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { windowActionPaneNode } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx";
import {
  chordUsesCanonicalKeyTokens,
  keyboardEventMatchesChord
} from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import {
  clipboardWriteFragmentFromEffect,
  ClipboardActionQueue,
  isWorkspaceClipboardAction,
  pasteActionWithRetainedFragment,
  pasteArgsFragment,
  workspacePasteKeybinding,
  routePasteFragment,
  externalTextFragment,
  fragmentTextLane,
  armSystemPaste,
  captureSystemPaste,
  readSystemClipboardText,
  writeSystemClipboardText
} from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import "../🧰️engine-contract-helpers/🟦️.ts";

const testPaste = <T extends { action: string; args?: unknown }>(action: T, fragment: unknown, systemText?: string) => {
  const addressed = { ...action, commandAddress: { owner: { app: clipboardCommand.owner }, commandId: action.action } };
  const { commandAddress: _, ...result } = pasteActionWithRetainedFragment(addressed, fragment, systemText);
  return result;
};

// 🧰️ Window Actions & Utilities Contract (WS-2): staged argument forms (P1/P2), palette redirect (P3),
// keybinding rule (P4), and registry-derived utility activation (P5).

describe("window action panel — staging and single dispatch (P1/P2)", () => {
  afterEach(() => cleanup());

  const numberArg = (id: string, required: boolean, def?: number): ResolvedActionArgDef => ({ id, label: id[0]!.toUpperCase() + id.slice(1), schema: { kind: "number", integer: false }, required, ...(def === undefined ? {} : { default: def }) });

  const twoArgAction: ResolvedActionDefinition = { id: "extrude", label: "Extrude", iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [numberArg("depth", true), numberArg("segments", true)] };
  const zeroArgAction: ResolvedActionDefinition = { id: "flatten", label: "Flatten", iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [] };
  const defaultedAction: ResolvedActionDefinition = { id: "bevel", label: "Bevel", iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [numberArg("radius", true, 2)] };

  function Harness({ actions, onExecute, disabled }: { actions: readonly ResolvedActionDefinition[]; onExecute: (descriptor: unknown) => void; disabled?: boolean }): ReactElement {
    const [expanded, setExpanded] = useState<string | null>(null);
    const [staged, setStaged] = useState<Record<string, Record<string, unknown>>>({});
    return createElement(WindowActionPane, {
      windowId: "w1",
      controllerId: "c",
      actions,
      expandedActionId: expanded,
      stagedArgsByKey: staged,
      disabled: Boolean(disabled),
      onExpandedChange: setExpanded,
      onStageArg: (actionId, argId, value) => setStaged((prev) => ({ ...prev, [actionStageKey("w1", actionId)]: { ...(prev[actionStageKey("w1", actionId)] ?? {}), [argId]: value } })),
      onResetArgs: (actionId) =>
        setStaged((prev) => {
          const next = { ...prev };
          delete next[actionStageKey("w1", actionId)];
          return next;
        }),
      onExecute,
    });
  }

  const buttonByText = (container: HTMLElement, text: string): HTMLButtonElement => {
    const match = [...container.querySelectorAll("button")].find((button) => button.textContent?.includes(text));
    if (!match) throw new Error(`button "${text}" not found`);
    return match as HTMLButtonElement;
  };

  const rowByText = (container: HTMLElement, text: string): HTMLElement => {
    const match = [...container.querySelectorAll('[role="treeitem"]')].find((row) => row.querySelector('[data-slot="tree-label"]')?.textContent?.trim() === text);
    if (!match) throw new Error(`tree row "${text}" not found`);
    return match as HTMLElement;
  };

  it("stages both args locally, dispatches nothing until Execute, then fires exactly one merged descriptor and keeps staged values", () => {
    const onExecute = vi.fn();
    const { container } = renderInShell("en", createElement(Harness, { actions: [twoArgAction], onExecute }));
    fireEvent.click(rowByText(container, "Extrude…"));
    const inputs = container.querySelectorAll('input[type="number"]');
    expect(inputs).toHaveLength(2);
    fireEvent.change(inputs[0]!, { target: { value: "3" } });
    fireEvent.change(inputs[1]!, { target: { value: "2" } });
    expect(onExecute).not.toHaveBeenCalled();
    fireEvent.click(buttonByText(container, "Execute"));
    expect(onExecute).toHaveBeenCalledTimes(1);
    expect(onExecute).toHaveBeenCalledWith({ controllerId: "c", action: "extrude", args: { depth: 3, segments: 2 } });
    expect((container.querySelectorAll('input[type="number"]')[0] as HTMLInputElement).value).toBe("3");
    fireEvent.click(buttonByText(container, "Execute"));
    expect(onExecute).toHaveBeenCalledTimes(2);
  });

  it("gates Execute on required args, but a default-satisfied required arg counts without staging", () => {
    const onExecute = vi.fn();
    const unavailable = (button: HTMLButtonElement) => [button.getAttribute("aria-disabled") === "true", button.disabled];
    const required = renderInShell("en", createElement(Harness, { actions: [twoArgAction], onExecute }));
    fireEvent.click(rowByText(required.container, "Extrude…"));
    expect(unavailable(buttonByText(required.container, "Execute")), "a gated Execute stays focusable, aria-disabled").toEqual([true, false]);
    fireEvent.click(buttonByText(required.container, "Execute"));
    expect(onExecute).not.toHaveBeenCalled();
    const inputs = required.container.querySelectorAll('input[type="number"]');
    fireEvent.change(inputs[0]!, { target: { value: "3" } });
    expect(unavailable(buttonByText(required.container, "Execute"))).toEqual([true, false]);
    fireEvent.change(inputs[1]!, { target: { value: "2" } });
    expect(unavailable(buttonByText(required.container, "Execute"))).toEqual([false, false]);
    cleanup();

    const defaulted = renderInShell("en", createElement(Harness, { actions: [defaultedAction], onExecute }));
    fireEvent.click(rowByText(defaulted.container, "Bevel…"));
    expect(unavailable(buttonByText(defaulted.container, "Execute"))).toEqual([false, false]);
    fireEvent.click(buttonByText(defaulted.container, "Execute"));
    expect(onExecute).toHaveBeenLastCalledWith({ controllerId: "c", action: "bevel", args: { radius: 2 } });
  });

  it("Reset restores defaults while keeping the form expanded", () => {
    const onExecute = vi.fn();
    const { container } = renderInShell("en", createElement(Harness, { actions: [defaultedAction], onExecute }));
    fireEvent.click(rowByText(container, "Bevel…"));
    const input = () => container.querySelector('input[type="number"]') as HTMLInputElement;
    expect(input().value).toBe("2");
    fireEvent.change(input(), { target: { value: "9" } });
    expect(input().value).toBe("9");
    fireEvent.click(buttonByText(container, "Reset"));
    expect(input().value).toBe("2");
    expect([...container.querySelectorAll("button")].some((b) => b.textContent?.includes("Execute"))).toBe(true);
  });

  it("a zero-arg action row fires immediately with no args object", () => {
    const onExecute = vi.fn();
    const { container } = renderInShell("en", createElement(Harness, { actions: [zeroArgAction], onExecute }));
    fireEvent.click(rowByText(container, "Flatten"));
    expect(onExecute).toHaveBeenCalledTimes(1);
    expect(onExecute).toHaveBeenCalledWith({ controllerId: "c", action: "flatten" });
  });

  it.each(["en", "de"] as const)("utility selections and presses stay in the addressed window (%s)", (locale) => {
    for (const row of utilityAssignmentCases.cases) {
      let state = initialShellState({ locale: "en", plugins: [], locks: { locale, terminology: "native" }, storage: createMemoryStoragePort() });
      const reference: Record<string, string | null> = Object.fromEntries(utilityAssignmentCases.windowIds.map(id => [id, null]));
      for (const step of row.steps) {
        const select = "select" in step && step.select === true;
        const toggle = step.kind === "press" && !select && reference[step.windowId] === step.utilityId;
        set(reference, [step.windowId], toggle ? null : step.utilityId || null);
        expect(reference, row.id).toEqual(step.expected);
        const utilityId = step.kind === "press" ? resolveAssignmentPress(state.actionPane.activeUtilityByWindowId[step.windowId], step.utilityId, select) : step.utilityId || null;
        state = shellReducer(state, { type: "SET_ACTIVE_UTILITY", windowId: step.windowId, utilityId });
        expect(Object.fromEntries(utilityAssignmentCases.windowIds.map((window) => [window, state.actionPane.activeUtilityByWindowId[window] ?? null])), row.id).toEqual(step.expected);
      }
    }
  });

  it("uses the same app-level tool press and assignment transitions as native", () => {
    let activeTool: string | null = null;
    for (const step of utilityAssignmentCases.toolTransitions) {
      activeTool = step.kind === "press" ? resolveAssignmentPress(activeTool, step.toolId) : step.toolId || null;
      expect(activeTool).toBe(step.expected);
    }
  });

  it.each(["en", "de"] as const)("initial window utility decisions follow declared arms and preserve resolved registers (%s)", async (locale) => {
    const { resolveInitialWindowUtility } = await import("@semio-tech/framework-manifest/utilities/initial");
    const { createVersionedRegisterV1 } = await import("../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts");
    const ajv = new Ajv2020({ strict: true, $data: true });
    const fixture = {...initialWindowUtilityCases,cases:initialWindowUtilityCases.cases.map(row=>{
      const activeUtilityByWindowId:Record<string,string|null>={};
      for(const[id,value]of Object.entries(row.activeUtilityByWindowId)){if(typeof value!=="string"&&value!==null)throw Error("Invalid authored utility register");activeUtilityByWindowId[id]=value;}
      return {...row,activeUtilityByWindowId};
    })};
    for (const row of fixture.cases) {
      const authored = { utilities: row.utilityIds, ...(row.initialUtilityId === null ? {} : { initialUtilityId: row.initialUtilityId }) };
      const actual = resolveInitialWindowUtility(row);
      expect(actual, row.id).toEqual(row.expected);
      const register = createVersionedRegisterV1<string | null>(row.activeUtilityByWindowId[row.windowId] ?? null);
      const before = register.read();
      if (actual.write) expect(register.write(actual.utilityId, null).kind).toBe("applied");
      else expect(register.read()).toBe(before);
      expect(register.read().value).toBe(row.expected.utilityId);
      if (actual.utilityId !== null) {
        const rendered = register.read();
        expect(register.write(null, rendered.generation).kind).toBe("applied");
        const cleared = { ...row, activeUtilityByWindowId: { ...row.activeUtilityByWindowId, [row.windowId]: null } };
        expect(resolveInitialWindowUtility(cleared)).toEqual({ write: false, utilityId: null });
        expect(register.write(actual.utilityId, rendered.generation).kind).toBe("refused");
        expect(register.read().value).toBeNull();
      }
      const key = row.windowId.replaceAll("~", "~0").replaceAll("/", "~1");
      const oracle = ajv.compile({
        type: "object",
        required: ["activeUtilityByWindowId", "initialUtilityId", "activeToolId", "actual"],
        properties: {
          activeUtilityByWindowId: { type: "object" },
          initialUtilityId: { type: ["string", "null"] },
          activeToolId: { type: ["string", "null"] },
          actual: { type: "object", required: ["write", "utilityId"], properties: { write: { type: "boolean" }, utilityId: { type: ["string", "null"] } } },
        },
        allOf: [{
          if: { properties: { activeUtilityByWindowId: { type: "object", properties: { [row.windowId]: {} }, required: [row.windowId] } } },
          then: { properties: { actual: { type: "object", properties: { write: { const: false }, utilityId: { const: { $data: `/activeUtilityByWindowId/${key}` } } } } } },
          else: {
            properties: { actual: { type: "object", properties: { write: { const: true }, utilityId: { const: { $data: "/initialUtilityId" } } } } },
          },
        }],
      });
      expect(oracle({ ...row, actual }), JSON.stringify(oracle.errors)).toBe(true);
    }
    expect(() => resolveInitialWindowUtility({ ...fixture.cases[0]!, initialUtilityId: "unknown" })).toThrow();
  });

  it("initial utility nullable admission preserves the resolved host context contract", async () => {
    const { testResolvedHostContext } = await import("@semio-tech/framework-manifest/view-context/testing/resolved-host-context");
    testResolvedHostContext();
  });

  it("admits each focused window's declared utility once and preserves clears and active tools", async () => {
    const { initialWindowUtilityWrites } = await import("@semio-tech/framework-manifest/utilities/initial");
    const windows = [{ id: "process-workpiece", windowKindId: "workpiece" }, { id: "second", windowKindId: "workpiece" }];
    const kinds = [{ id: "workpiece", utilities: ["select", "cut"], initialUtilityId: "select" }];
    const writes = initialWindowUtilityWrites(windows, kinds, {});
    expect(writes).toEqual([{ windowId: "process-workpiece", utilityId: "select" }, { windowId: "second", utilityId: "select" }]);
    expect(initialWindowUtilityWrites(windows, kinds, { "process-workpiece": null, second: "cut" })).toEqual([]);
  });

  it.each(["en", "de"] as const)("initial utility registers preserve an explicit clear in the store and guest projection (%s)", (locale) => {
    const row = initialWindowUtilityCases.cases.find((row) => row.id === "fresh-window-without-initial")!;
    const state = initialShellState({ locale: "en", plugins: [], locks: { locale, terminology: "native" }, storage: createMemoryStoragePort() });
    const action = { type: "SET_ACTIVE_UTILITY" as const, windowId: row.windowId, utilityId: null };
    const cleared = shellReducer(state, action);
    expect(Object.hasOwn(cleared.actionPane.activeUtilityByWindowId, row.windowId)).toBe(true);
    expect(cleared.actionPane.activeUtilityByWindowId[row.windowId]).toBeNull();
    expect(shellReducer(cleared, action)).toBe(cleared);
    const projected = buildActiveUtilityByWindowId(cleared.actionPane.activeUtilityByWindowId);
    expect(projected).toEqual({ [row.windowId]: null });
    const view = parseResolvedPluginViewState({ locale, terminology: "native", windowInstances: [{ id: row.windowId, windowKindId: "drawing-composite" }], activeUtilityByWindowId: projected });
    expect(view.activeUtilityByWindowId).toEqual(projected);
    const addressed = windowViewContext({ ...view, activeUtilityId: "pen" }, row.windowId)!;
    expect(addressed.activeUtilityId).toBeUndefined();
    expect(addressed.activeUtilityByWindowId).toEqual(projected);
  });

  it("renders every row disabled when an active utility gates actions", () => {
    const onExecute = vi.fn();
    const { container } = renderInShell("en", createElement(Harness, { actions: [zeroArgAction], onExecute, disabled: true }));
    fireEvent.click(rowByText(container, "Flatten"));
    expect(onExecute).not.toHaveBeenCalled();
  });

  it.each(["en", "de"])("neutral utility declarations keep mounted palette commands executable (%s)", (locale) => {
    const actions = utilityActionPolicy.actions.map((id) => ({ id, label: { native: { en: id, de: id }, reuse: { en: id, de: id } }, iconId: "box", semantics: actionSemanticsForKind(id === "exportDocument" ? "view" : "mutation"), kind: id === "exportDocument" ? "view" : "mutation", inPalette: true, args: [] })) as ActionDefinition[];
    const windowKind = { id: utilityActionPolicy.windowKind, actions } as unknown as AppWindowKindDefinition;
    const execute = vi.fn();
    const { container, rerender } = renderInShell("en", createElement("div"));
    for (const policy of [...utilityActionPolicy.utilities, { id: "foreign-modal-tool", allowsActionsWhileActive: false }]) {
      const app = { controllerId: "policy-controller", windowKinds: [windowKind], utilities: [policy] } as unknown as AppDefinition;
      const before = execute.mock.calls.length;
      const node = windowActionPaneNode(app, windowKind, windowKind.id, { expandedByWindowId: {}, stagedArgsByKey: {}, activeUtilityByWindowId: { [windowKind.id]: policy.id } }, execute, vi.fn(), undefined, "native", locale);
      rerender(createElement("div", null, node));
      for (const id of utilityActionPolicy.actions) fireEvent.click(rowByText(container, id));
      expect(execute.mock.calls.slice(before).map(([action]) => action.action)).toEqual(policy.allowsActionsWhileActive ? utilityActionPolicy.actions : []);
    }
    cleanup();
  });

  it("gates each mounted action rail by its own initial or explicitly cleared utility", () => {
    const action = { id: "apply", label: { native: { en: "Apply", de: "Anwenden" }, reuse: { en: "Apply", de: "Anwenden" } }, iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [] };
    const windowKind = { id: "canvas", actions: [action], utilities: ["modal"], initialUtilityId: initialActionPolicy.initialUtilityId } as unknown as AppWindowKindDefinition;
    const app = { controllerId: "c", windowKinds: [windowKind], utilities: [{ id: "modal", allowsActionsWhileActive: false }] } as unknown as AppDefinition;
    const execute = vi.fn();
    const pane = (windowId: string, activeUtilityByWindowId: Record<string, string | null>) => windowActionPaneNode(app, windowKind, windowId, { expandedByWindowId: {}, stagedArgsByKey: {}, activeUtilityByWindowId }, execute, vi.fn(), undefined, "native", "en");
    const cases: { register: Record<string, string | null>; allowed: string[] }[] = initialActionPolicy.cases.map(({ register, allowed }) => ({ register: Object.fromEntries(Object.entries(register)), allowed }));
    const [initial, switched] = cases;
    const validate = new Ajv2020().compile({ type: "object", required: ["register", "allowed"], properties: { register: { type: "object" }, allowed: { type: "array", items: { enum: ["first", "second"] }, uniqueItems: true } }, allOf: ["first", "second"].map((id) => ({ if: { properties: { register: { required: [id], properties: { [id]: { type: "null" } } } } }, then: { properties: { allowed: { contains: { const: id } } } }, else: { properties: { allowed: { not: { contains: { const: id } } } } } })) });
    expect(cases.every((row) => validate(row))).toBe(true);
    const { container, rerender } = renderInShell("en", createElement("div", null, pane("first", initial!.register), pane("second", initial!.register))); 
    const rows = () => [...container.querySelectorAll('[role="treeitem"]')].filter((row) => row.querySelector('[data-slot="tree-label"]')?.textContent?.trim() === "Apply");
    expect(rows()).toHaveLength(2);
    fireEvent.click(rows()[0]!);
    fireEvent.click(rows()[1]!);
    expect(execute.mock.calls.map(([value]) => value.provenance.windowId)).toEqual(initial!.allowed);
    rerender(createElement("div", null, pane("first", switched!.register), pane("second", switched!.register)));
    fireEvent.click(rows()[0]!);
    fireEvent.click(rows()[1]!);
    expect(execute.mock.calls.map(([value]) => value.provenance.windowId)).toEqual([...initial!.allowed, ...switched!.allowed]);
  });

  it("keeps app commands and hosted window actions with matching ids independently selectable", () => {
    const fixture = initialActionPolicy.searchScope;
    const valid = new Ajv2020().compile({ type: "object", required: ["id", "windows", "expectedRoutes"], properties: { id: { type: "string" }, windows: { type: "array", minItems: 2, maxItems: 2, uniqueItems: true, items: { type: "string" } }, expectedRoutes: { type: "array", minItems: 3, maxItems: 3, uniqueItems: true, prefixItems: [{ const: "command" }, { const: fixture.windows[0] }, { const: fixture.windows[1] }] } } });
    expect(valid(fixture)).toBe(true);
    const action = { id: fixture.id, label: { native: { en: "Pane inspect", de: "Pane inspect" }, reuse: { en: "Pane inspect", de: "Pane inspect" } }, iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [] };
    const kind = { id: "canvas", actions: [action] } as unknown as AppWindowKindDefinition;
    const app = { id: "editor", controllerId: "c", windowKinds: [kind], panelTabs: [] } as unknown as AppDefinition;
    const windows = new Map(fixture.windows.map((id) => [id, kind]));
    const mounts = { current: new Map([...windows.keys()].map((id) => [id, Symbol(id)])) };
    const dispatch = vi.fn();
    const onAction = vi.fn();
    const onCommand = vi.fn();
    const command = { definition: { ...action, label: "App inspect", category: "general", keybindings: [] }, address: { owner: { app: { pluginId: "plugin", appId: "editor" } }, commandId: fixture.id } };
    function SearchHarness({ activeWindowId }: { activeWindowId: string }) {
      const windowMenu = useWindowMenuActions({ app, focusedProgram: { pluginId: "plugin", appId: "editor", instanceId: 7 }, windows, mountedWindowOwnersRef: mounts, dispatch, onAction } as unknown as Parameters<typeof useWindowMenuActions>[0]);
      const { searchItems } = useSearchItems({ windowMenu, keysByActionId: new Map(), session: { app }, appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en", onAction, dispatch, resolvedCommands: [command], mobile: false, onCommand, hostMode: false, panel: null, spacePrograms: [], loadedPlugins: [], spawnProgram: vi.fn(), hostControllerId: "host", activeWindowId, focusedApp: app, historyUndoBlock: null, historyRedoBlock: null } as unknown as Parameters<typeof useSearchItems>[0]);
      return createElement("div", null, ...searchItems.filter((item) => item.id.startsWith("command.") || item.id.startsWith("window-action.")).map((item) => createElement("button", { key: item.id, onClick: item.onSelect }, item.label)));
    }
    const { container, rerender } = renderInShell("en", createElement(SearchHarness, { activeWindowId: fixture.windows[0]! }));
    fireEvent.click(buttonByText(container, "App inspect"));
    fireEvent.click(buttonByText(container, "Pane inspect"));
    expect(onCommand).toHaveBeenCalledWith(command.address);
    expect(onAction.mock.calls.map(([value]) => value.provenance.windowId)).toEqual(fixture.expectedRoutes.slice(1, 2));
    rerender(createElement(SearchHarness, { activeWindowId: fixture.windows[1]! }));
    fireEvent.click(buttonByText(container, "Pane inspect"));
    expect(onAction.mock.calls.map(([value]) => value.provenance.windowId)).toEqual(fixture.expectedRoutes.slice(1));
  });

  it("stamps a rail execution with its own window id, never the focused window's (language-agnostic: provenance.windowId === the rail's window)", () => {
    const action = { id: "setSnapshotValue", label: { native: { en: "Set Value", de: "Wert setzen" }, reuse: { en: "Set Value", de: "Wert setzen" } }, iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [] };
    const windowKind = { id: "s.stdio.window.snapshot-details", actions: [action] } as unknown as AppWindowKindDefinition;
    const app = { controllerId: "c", windowKinds: [windowKind], utilities: [] } as unknown as AppDefinition;
    const execute = vi.fn();
    const node = windowActionPaneNode(app, windowKind, "space-1::s.stdio.window.snapshot-details", { expandedByWindowId: {}, stagedArgsByKey: {}, activeUtilityByWindowId: {} }, execute, vi.fn(), undefined, "native", "en");
    const { container } = renderInShell("en", createElement("div", null, node));
    fireEvent.click(rowByText(container, "Set Value"));
    expect(execute).toHaveBeenCalledTimes(1);
    const dispatched = execute.mock.calls[0]![0];
    expect(dispatched.action).toBe("setSnapshotValue");
    expect(dispatched.provenance).toMatchObject({ windowId: "space-1::s.stdio.window.snapshot-details", origin: "user", causedBy: null });
    expect(inputActionWindowV1(dispatched, "pdf.thumbnails")).toBe("space-1::s.stdio.window.snapshot-details");
    cleanup();
  });

  it("groups actions into category sections like the command panel", () => {
    const createAction: ResolvedActionDefinition = { id: "box", label: "Box", iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, category: "create", args: [] };
    const transformAction: ResolvedActionDefinition = { id: "move", label: "Move", iconId: "move", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, category: "transform", args: [] };
    const historyAction: ResolvedActionDefinition = { id: "undo", label: "Undo", iconId: "undo", semantics: actionSemanticsForKind("history"), kind: "history", inPalette: true, args: [] };
    const uncategorizedAction: ResolvedActionDefinition = { id: "flatten2", label: "Flatten2", iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [] };
    const { container } = renderInShell("en", createElement(Harness, { actions: [createAction, transformAction, historyAction, uncategorizedAction], onExecute: vi.fn() }));
    const textOf = (text: string) => [...container.querySelectorAll("*")].some((el) => el.textContent?.trim() === text && el.children.length === 0);
    expect(textOf("Create")).toBe(true);
    expect(textOf("Transform")).toBe(true);
    expect(textOf("History")).toBe(true);
    expect(textOf("Actions")).toBe(true);
    expect(rowByText(container, "Box")).toBeTruthy();
    expect(rowByText(container, "Move")).toBeTruthy();
    expect(rowByText(container, "Undo")).toBeTruthy();
    expect(rowByText(container, "Flatten2")).toBeTruthy();
  });

  const paneRowIds = (actions: readonly ActionDefinition[]): string[] => {
    const windowKind = { id: "main", actions } as unknown as AppWindowKindDefinition;
    const app = { controllerId: "c", windowKinds: [windowKind], utilities: [] } as unknown as AppDefinition;
    const node = windowActionPaneNode(app, windowKind, "main", { expandedByWindowId: {}, stagedArgsByKey: {}, activeUtilityByWindowId: {} }, vi.fn(), vi.fn());
    if (node === undefined) return [];
    return [...renderInShell("en", createElement("div", null, node)).container.querySelectorAll('[id^="action."]')].map((row) => row.id);
  };

  it("a 32-row rail scrolls its own band and keeps the staged-argument form inside it", () => {
    const rows: ResolvedActionDefinition[] = Array.from({ length: 32 }, (_, index) => ({
      id: `row${index}`,
      label: `Row ${index}`,
      iconId: "box",
      semantics: actionSemanticsForKind("mutation"),
      kind: "mutation",
      inPalette: true,
      args:
        index === 31
          ? [
              {
                id: "kind",
                label: "Kind",
                schema: {
                  kind: "string",
                  options: [
                    { value: "inputSlider", label: "inputSlider" },
                    { value: "note", label: "note" },
                  ],
                },
                required: true,
              },
            ]
          : [],
    }));
    const { container } = renderInShell("en", createElement(Harness, { actions: rows, onExecute: vi.fn() }));
    const pane = container.querySelector('[data-slot="window-action-pane"]');
    expect(pane).toBeTruthy();
    const rowsRegion = pane!.querySelector('[data-slot="tree"]');
    expect(rowsRegion?.classList.contains("overflow-y-auto")).toBe(true);
    expect(pane!.classList.contains("overflow-y-auto")).toBe(false);
    expect(pane!.classList.contains("min-h-0")).toBe(true);
    expect(pane!.classList.contains("flex-1")).toBe(true);
    expect(container.querySelectorAll('[id^="action.row"]').length).toBeGreaterThanOrEqual(32);
    fireEvent.click(rowByText(container, "Row 31…"));
    const control = pane!.querySelector('[id="action.row31.arg.kind"]');
    const execute = [...pane!.querySelectorAll("button")].find((button) => button.id.includes("row31") && button.id.endsWith("execute"));
    expect(control).toBeTruthy();
    expect(execute).toBeTruthy();
  });

  it("renders only palette-eligible rows, and no rail at all when every declared action is dispatch plumbing", () => {
    const action = (id: string, inPalette: boolean, category?: string): ActionDefinition => ({
      id,
      label: id,
      iconId: "box",
      semantics: actionSemanticsForKind("shell"),
      kind: "shell",
      inPalette,
      ...(category === undefined ? {} : { category }),
      args: [],
    });
    expect(paneRowIds([action("worldPointerDown", false), action("exportSnapshot", true, "file"), action("interactionSelect", false)])).toEqual(["action.category.file", "action.exportSnapshot"]);
    cleanup();
    expect(paneRowIds([action("worldPointerDown", false), action("noteShellCommand", false)])).toEqual([]);
  });
});

describe("palette redirect and keybinding rule (P3/P4)", () => {
  const argAction: ActionDefinition = {
    id: "extrude",
    label: "Extrude",
    iconId: "box",
    semantics: actionSemanticsForKind("mutation"),
    kind: "mutation",
    inPalette: true,
    args: [{ id: "depth", label: "Depth", schema: { kind: "number", integer: false }, required: true }],
  };
  const zeroAction: ActionDefinition = { id: "flatten", label: "Flatten", iconId: "box", semantics: actionSemanticsForKind("mutation"), kind: "mutation", inPalette: true, args: [] };

  it("only actions with a user-facing arg redirect to a staged form (P3 decision)", () => {
    const hiddenAction: ActionDefinition = { ...zeroAction, id: "toolRunStart", args: [{ id: "toolId", label: "Tool", schema: { kind: "string", options: [] }, presentation: { kind: "hidden" }, required: true }] };
    expect(actionRequiresStagedForm(argAction)).toBe(true);
    expect(actionRequiresStagedForm(zeroAction)).toBe(false);
    expect(actionRequiresStagedForm(hiddenAction)).toBe(false);
    expect(actionRequiresStagedForm({ args: [...hiddenAction.args!, ...argAction.args!] })).toBe(true);
  });

  it("matches chord key tokens against event.key verbatim per ⌨️chord-key-tokens fixture", () => {
    const forbidden = chordKeyTokensFixture.forbiddenKeyNames as string[];
    for (const name of forbidden) {
      expect(chordUsesCanonicalKeyTokens(`mod+${name}`)).toBe(false);
      expect(keyboardEventMatchesChord({ key: ".", ctrlKey: true, metaKey: false, shiftKey: false, altKey: false }, `mod+${name}`)).toBe(false);
    }
    for (const row of chordKeyTokensFixture.canonical as { chord: string; eventKey: string }[]) {
      expect(chordUsesCanonicalKeyTokens(row.chord)).toBe(true);
      expect(keyboardEventMatchesChord({ key: row.eventKey, ctrlKey: true, metaKey: false, shiftKey: false, altKey: false }, row.chord)).toBe(true);
    }
  });

  it("keybinding intent: arg-less fires, arg-action opens unless already expanded and valid then executes (P4)", () => {
    expect(resolveKeybindingIntent(zeroAction, null, {})).toEqual({ kind: "fire" });
    expect(resolveKeybindingIntent(undefined, null, {})).toEqual({ kind: "fire" });
    expect(resolveKeybindingIntent(argAction, null, {})).toEqual({ kind: "open", actionId: "extrude" });
    expect(resolveKeybindingIntent(argAction, "other", { depth: 3 })).toEqual({ kind: "open", actionId: "extrude" });
    expect(resolveKeybindingIntent(argAction, "extrude", {})).toEqual({ kind: "open", actionId: "extrude" });
    expect(resolveKeybindingIntent(argAction, "extrude", { depth: 4 })).toEqual({ kind: "execute", actionId: "extrude", args: { depth: 4 } });
  });

  it("retains a clipboardWrite fragment and injects it onto the next paste dispatch", () => {
    const fragment = { objects: [{ id: "slab-1" }] };
    expect(clipboardWriteFragmentFromEffect({ notify: { message: "x" } })).toBeUndefined();
    expect(clipboardWriteFragmentFromEffect({ clipboardWrite: { fragment } })).toBe(fragment);
    expect(testPaste({ action: "copy" }, fragment)).toEqual({ action: "copy" });
    expect(testPaste({ action: "paste" }, undefined)).toEqual({ action: "paste" });
    expect(testPaste({ action: "paste", args: { fragment: { kept: true } } }, fragment)).toEqual({ action: "paste", args: { fragment: { kept: true } } });
    expect(testPaste({ action: "paste" }, fragment)).toEqual({ action: "paste", args: { fragment } });
    expect(pasteArgsFragment({ args: { fragment } })).toBe(fragment);
    expect(pasteArgsFragment({ args: {} })).toBeUndefined();
  });

  it("routes a paste to the retained native fragment or to the external plain text", () => {
    const retained = { schema: "stdio.xlsx.clipboard.range", dslText: "1\t2\n3\t4", packBytes: [1] };
    expect(fragmentTextLane(retained)).toBe("1\t2\n3\t4");
    expect(fragmentTextLane(undefined)).toBeUndefined();
    expect(routePasteFragment(retained, undefined)).toBe(retained);
    expect(routePasteFragment(retained, "")).toBe(retained);
    expect(routePasteFragment(retained, "1\t2\n3\t4")).toBe(retained);
    expect(routePasteFragment(retained, "1\t2\r\n3\t4\r\n")).toBe(retained);
    expect(routePasteFragment(retained, "a\tb")).toEqual(externalTextFragment("a\tb"));
    expect(routePasteFragment(undefined, "a\tb")).toEqual(externalTextFragment("a\tb"));
    expect(routePasteFragment(undefined, undefined)).toBeUndefined();
    expect(externalTextFragment("x")).toEqual({ schema: "text.plain", mediaType: { class: "text", form: "document" }, dslText: "x", sourceApp: "system-clipboard", label: "" });
  });

  it("reads the system clipboard only after the pending publication settled, so a paste right after a copy routes the retained fragment", async () => {
    let stored = "previous copy";
    const release: Array<() => void> = [];
    vi.stubGlobal("navigator", {
      clipboard: { writeText: (text: string) => new Promise<void>(resolve => release.push(() => { stored = text; resolve(); })), readText: async () => stored },
      permissions: { query: async () => ({ state: "granted" }) }
    });
    try {
      const retained = { schema: "sourcing.clipboard.v1", dslText: "{\"items\":[1]}", mediaType: { class: "kit", form: "kit" } };
      const published = writeSystemClipboardText(retained);
      const read = readSystemClipboardText();
      await new Promise(resolve => setTimeout(resolve, 0));
      release.splice(0).forEach(run => run());
      await published;
      const systemText = await read;
      expect(systemText).toBe(retained.dslText);
      expect(routePasteFragment(retained, systemText)).toBe(retained);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it("treats a refused system publication as non-authoritative, so the retained fragment pastes instead of stale text", async () => {
    vi.stubGlobal("navigator", {
      clipboard: { writeText: async () => { throw new Error("denied"); }, readText: async () => "stale outside text" },
      permissions: { query: async () => ({ state: "granted" }) }
    });
    const retained = { schema: "sourcing.clipboard.v1", dslText: "{\"items\":[2]}" };
    try {
      expect(await writeSystemClipboardText(retained)).toBe(false);
      expect(routePasteFragment(retained, await readSystemClipboardText())).toBe(retained);
    } finally {
      vi.stubGlobal("navigator", { clipboard: { writeText: async () => undefined } });
      await writeSystemClipboardText(retained);
      vi.unstubAllGlobals();
    }
  });

  it("injects the routed fragment on paste and never forwards the carried system text", () => {
    const retained = { dslText: "1\t2" };
    expect(testPaste({ action: "paste", args: { windowId: "w", systemText: "1\t2" } }, retained)).toEqual({ action: "paste", args: { windowId: "w", fragment: retained } });
    expect(testPaste({ action: "paste", args: { windowId: "w", systemText: "outside" } }, retained)).toEqual({ action: "paste", args: { windowId: "w", fragment: externalTextFragment("outside") } });
    expect(testPaste({ action: "paste", args: { windowId: "w" } }, retained, "outside")).toEqual({ action: "paste", args: { windowId: "w", fragment: externalTextFragment("outside") } });
    expect(testPaste({ action: "paste", args: { systemText: "x" } }, undefined, undefined)).toEqual({ action: "paste", args: { fragment: externalTextFragment("x") } });
    expect(testPaste({ action: "paste", args: { fragment: { kept: true }, systemText: "x" } }, retained)).toEqual({ action: "paste", args: { fragment: { kept: true } } });
    expect(testPaste({ action: "copy", args: { systemText: "x" } }, retained)).toEqual({ action: "copy", args: { systemText: "x" } });
  });

  it("arms a paste shortcut for the DOM paste event text and falls back to the retained copy on timeout", async () => {
    const target = new EventTarget();
    const seen: (string | null | undefined)[] = [];
    armSystemPaste(target, (text) => seen.push(text), 20);
    const event = Object.assign(new Event("paste", { cancelable: true }), { clipboardData: { getData: (type: string) => (type === "text/plain" ? "a\tb" : "") } });
    target.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(seen).toEqual(["a\tb"]);
    armSystemPaste(target, (text) => seen.push(text), 10);
    await new Promise((resolve) => setTimeout(resolve, 40));
    expect(seen).toEqual(["a\tb", undefined]);
    target.dispatchEvent(new Event("paste"));
    expect(seen).toHaveLength(2);
  });

  it("uses DOM paste text only when no workspace publication crosses its capture", async () => {
    const target = new EventTarget();
    const emitPaste = (text: string) => target.dispatchEvent(Object.assign(new Event("paste", { cancelable: true }), { clipboardData: { getData: () => text } }));
    vi.stubGlobal("navigator", { clipboard: { writeText: async () => undefined } });
    try {
      const readExternal = captureSystemPaste(target);
      emitPaste("external text");
      await expect(readExternal()).resolves.toBe("external text");

      const readAfterCopy = captureSystemPaste(target);
      emitPaste("previous clipboard text");
      await writeSystemClipboardText({ dslText: "new workspace copy" });
      await expect(readAfterCopy()).resolves.toBeUndefined();

      const publication = writeSystemClipboardText({ dslText: "latest workspace copy" });
      const readDuringCopy = captureSystemPaste(target);
      emitPaste("previous workspace copy");
      await publication;
      await expect(readDuringCopy()).resolves.toBeUndefined();
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it("accepts only the addressed app clipboard command and carries the fixture through the real command ingress", async () => {
    const fixture = clipboardCommand;
    const validate = new Ajv2020().compile({ type: "object", required: ["owner", "windowId", "selection", "fragment", "externalText"], properties: { owner: { type: "object", required: ["pluginId", "appId"], properties: { pluginId: { type: "string", minLength: 1 }, appId: { type: "string", minLength: 1 } }, additionalProperties: false }, windowId: { type: "string", minLength: 1 }, selection: { type: "array", items: { type: "string" }, minItems: 1 }, fragment: { type: "object", required: ["schema", "dslText", "packBytes"], properties: { schema: { type: "string" }, dslText: { type: "string" }, packBytes: { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } } }, additionalProperties: false }, externalText: { type: "string" } }, additionalProperties: false });
    expect(validate(fixture)).toBe(true);
    const address = { owner: { app: fixture.owner }, commandId: "paste" };
    const requested = { action: "paste", commandAddress: address, args: { windowId: fixture.windowId, selection: fixture.selection } };
    expect(isWorkspaceClipboardAction(requested, fixture.owner)).toBe(true);
    expect(isWorkspaceClipboardAction({ ...requested, commandAddress: { owner: { plugin: { pluginId: fixture.owner.pluginId } }, commandId: "paste" } }, fixture.owner)).toBe(false);
    expect(isWorkspaceClipboardAction({ ...requested, commandAddress: { owner: { mode: { ...fixture.owner, modeId: "view" } }, commandId: "paste" } }, fixture.owner)).toBe(false);
    expect(isWorkspaceClipboardAction(requested, { ...fixture.owner, appId: "other" })).toBe(false);
    expect(isWorkspaceClipboardAction({ action: "paste" }, fixture.owner)).toBe(false);
    expect(isWorkspaceClipboardAction({ action: "paste" })).toBe(false);
    expect(pasteActionWithRetainedFragment({ action: "paste" }, fixture.fragment)).toEqual({ action: "paste" });
    const routed = pasteActionWithRetainedFragment(requested, fixture.fragment);
    expect(routed).toEqual({ ...requested, args: { ...requested.args, fragment: fixture.fragment } });
    let encoded: Uint8Array | undefined;
    const client = { command: async (bytes: Uint8Array) => { encoded = bytes; return []; } };
    await performInvocation(client as never, 7, { address, arguments: routed.args }, "command", { locale: "en", terminology: "native" });
    expect(encoded).toBeDefined();
    expect(decodePackValue(encoded!)).toEqual({ address, arguments: { ...requested.args, fragment: { ...fixture.fragment, packBytes: fixture.fragment.packBytes.map(byte => packUInt(BigInt(byte))) } } });
    let actionWire: Uint8Array | undefined;
    await performInvocation({ command: async (bytes: Uint8Array) => { actionWire = bytes; return []; } } as never, 8, { address: { ...fixture.owner, windowKindId: "preview", actionId: "paste" }, arguments: { fragment: fixture.fragment } }, "action", { locale: "en", terminology: "native" });
    const actionDecoded = decodePackValue(actionWire!) as { arguments: { fragment: { packBytes: unknown[] } } };
    expect(actionDecoded.arguments.fragment.packBytes).not.toEqual(fixture.fragment.packBytes.map(byte => packUInt(BigInt(byte))));
  });

  it("retains exact clipboard bytes through the paste invocation Pack boundary", () => {
    const fragment = { schema: "stdio.pdf.clipboard.objects", dslText: "PDF text", packBytes: [0, 65, 255] };
    const args = { fragment, position: [72, 720, 0] };
    const wire = decodePackValue(encodePackValue(pasteArgumentsWithIntegerCarriers(args)));
    expect(wire).toEqual({ fragment: { ...fragment, packBytes: [packUInt(0n), packUInt(65n), packUInt(255n)] }, position: args.position });
    const textOnly = { fragment: { dslText: fragment.dslText } };
    expect(pasteArgumentsWithIntegerCarriers(textOnly)).toBe(textOnly);
  });

  it("reads the latest workspace fragment in submission order while ordinary input continues", async () => {
    const queue = new ClipboardActionQueue();
    let finishCopy!: () => void;
    const copyMayFinish = new Promise<void>((resolve) => { finishCopy = resolve; });
    let fragment: unknown = clipboardOrder.initial;
    let writes = 0;
    const pasted: unknown[] = [];
    const { windowId } = clipboardOrder.placement;
    expect(workspacePasteKeybinding("copy", windowId)).toBeUndefined();
    expect(workspacePasteKeybinding("paste", windowId)).toEqual({ action: "paste", args: { windowId } });
    const owner = clipboardCommand.owner;
    const actions = clipboardOrder.submitted.map((action) => {
      const address = { owner: { app: owner }, commandId: action };
      if (action === "paste") {
        const presentation = workspacePasteKeybinding(action, windowId);
        if (!presentation) throw new Error("Paste shortcut requires dispatch");
        const requested = { ...presentation, commandAddress: address };
        return queue.run(requested, async () => {
          const dispatched = pasteActionWithRetainedFragment(requested, fragment);
          expect(dispatched.args.windowId).toBe(windowId);
          pasted.push(pasteArgsFragment(dispatched));
        }, owner);
      }
      return queue.run({ action, commandAddress: address }, async () => {
        const index = writes++;
        if (index === 0) await copyMayFinish;
        fragment = clipboardOrder.copied[index];
      }, owner);
    });

    expect(queue.pending).toBe(true);
    await expect(queue.run({ action: "worldRelocate" }, async () => "moved")).resolves.toBe("moved");
    expect(pasted).toEqual([]);
    finishCopy();
    await Promise.all(actions);
    expect(pasted).toEqual(clipboardOrder.pasted);
    expect(queue.pending).toBe(false);
  });
});
