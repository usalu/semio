/** 🪟️ A spawned program is a member of the shell session — the laws behind
 * `📓️s5-spawned-app-windows-in-s.md`.
 *
 * 🏁️ The defect these pin: the React shell derived every window instance it showed from
 * `sessionWindowInstances(session.app, …)`, while `spawnProgram` put the spawned app in the host
 * panel and never gave it windows. Measured on the real `s` host: after spawning `draw` the
 * breadcrumb read `semio · drawing`, `[data-window-id]` was `[]`, and the canvas painted
 * "Drag windows from Display in the navbar, or restore a saved layout" (ticket 26/09/18, S4 §5.2).
 *
 * The canvas half is driven against the REAL `Mode` renderer, not an oracle of it: the pruning that
 * emptied the shell is `resolveModeLayout` → `reconcileWindows` inside that component. */
import { cleanup, render, fireEvent } from "@semio-tech/ui-react/test";
import { Mode, type ModeWindowDescriptor } from "@semio-tech/ui-react";
import { type WindowLayoutDropZone, type WindowLayoutNode, collectWindowIds } from "@semio-tech/ui-layout";
import { createNamedLayout } from "@semio-tech/framework";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020";
import paneLifetime from "./mode-pane-lifetime.json" with { type: "json" };
import { createWindowMountRegistryV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts";
import { manifestUtilitiesInitialFixture as initialUtilityCases, manifestViewContextSchema as viewContextSchema } from "@semio-tech/framework-manifest/testing/fixtures";
import { parseResolvedPluginViewState } from "@semio-tech/framework-manifest/view-state-and-public-invocation";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { bindingRosterKeyV1, retiredBindingsV1 } from "../../🧱️elements/🐚️Shell/🗃️state-shapes/program-owner.ts";
import { ownedByReplacedInstanceV1, staleAfterReplacementV1, windowKeyRetiredV1 } from "../../🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";
import ownerRows from "./🧫️program-owner.json" with { type: "json" };
import bindingRows from "./🧫️binding-roster.json" with { type: "json" };
import { replaceSpawnedSurfaceV1 } from "../../🧱️elements/🏛️ShellHost/🛫️spawned-session/👁️switch-spawned-role/🟦️.ts";
import { windowDocumentScopeV1, windowIdentityAttributesV1 } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🪪️window-identity/🟦️.ts";
import { prepareDocumentSurfaceV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/📄️document/🟦️.ts";
import { parkDocumentOpeningReplacementV1, settleDocumentOpeningReplacementV1 } from "../../🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { buildSpacePanelState, type SpawnedAppEntry } from "../../🧱️elements/🛠️ShellHelpers/📌️panel/🟦️.ts";

import { mountedProgramV1, programOfWindowV1 } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️program-of-window/🟦️.ts";
import { buildDispatchViewState, resolveDispatchTarget } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import { createToolRegistersV1 } from "../../🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import {
  contributionsReceiverSessionV1,
  spawnedProgramViewStateV1,
  focusedProgramKeyV1,
  focusedProgramV1,
  guestActiveUtilityByWindowIdV1,
  programKeyedEntriesV1,
  guestWindowIdV1,
  createProgramHistoryStoreV1,
  programHistoryKeyV1,
  programHistoryProjectionV1,
  programHistoryProjectionsAfterPatchV1,
  programHistoryProjectionsRetainedV1,
  renameLayoutWindowIdsV1,
  spawnedBridgeCensusV1,
  spawnedGuestWindowInstancesV1,
  spawnedIdOfWindowInstanceV1,
  spawnedLayoutRenameV1,
  spawnedProgramWindowInstancesV1,
  spawnedWindowInstanceIdV1,
  spawnedWindowKindOfInstanceV1,
  spawnProgramRefusalCodeV1,
  spawnProgramRefusalNoticeTextV1,
  SPAWN_PROGRAM_REFUSAL_LABELS_V1,
} from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🟦️.ts";
import {
  applyUiRefreshResponseToCache,
  buildUiRefreshRequest,
  type UiRefreshCache
} from "../../🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";
import { EMPTY_APP_LABELS_OVERLAY } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import {
  frameworkLayoutDeclaredInstances,
  resolveFrameworkLayoutSeed
} from "../../🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { historyPatchShouldApplyV1 } from "../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import declaredInstancesFixture from "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🪟️declared-instances.json";
import contributionsReceiverFixture from "../../🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🧩️contributions-receiver.json";
import { resolveAppSurfaceSessionFactory } from "../../🧱️elements/🪪️WasmSessionLoader/🟦️.tsx";
import { type AppSurfaceSessionFactory } from "@semio-tech/framework/canvas/react-renderer";
import { useApplyNamedLayoutState } from "../../🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts";
import { useHandleTemplateDropState } from "../../🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🟠️handle-template-drop/🟦️.ts";
import { SpawnedWorkspaceStoreV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🗂️workspace/🟦️.ts";
import workspaceFixture from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/🗂️workspace/🧪️tests/🔣️.json";
import modeToolTransitions from "./mode-tool-transitions.json";

afterEach(cleanup);
beforeEach(() => vi.stubGlobal("ResizeObserver", class { observe(): void {} unobserve(): void {} disconnect(): void {} }));
afterEach(() => vi.unstubAllGlobals());

it("keeps a mounted Display template drop with its exact spawned workbook owner", () => {
  const first = { ...workspaceFixture.binding, label: "First", breadcrumb: [] };
  const second = { ...first, id: "spawned-2", instanceId: 4, label: "Second" };
  const store = new SpawnedWorkspaceStoreV1();
  const layout = workspaceFixture.layout as WindowLayoutNode;
  if (layout.kind === "window") throw new Error("Expected a layout with both worksheet windows.");
  const firstBefore = store.seed(first, { kind: "ephemeral", slotId: "first" }, layout, workspaceFixture.kinds, "edit");
  const secondBefore = store.seed(second, { kind: "ephemeral", slotId: "second" }, layout, workspaceFixture.kinds, "edit");
  const panel = (activeSpawnedId: string) => JSON.stringify(buildSpacePanelState([first, second], "display", activeSpawnedId));
  const live = { pluginId: "shell", instanceId: 0, app: { id: "home" }, viewState: { panelJson: panel(first.id) } };
  const namedLayout = createNamedLayout("original", "Original", { root: layout }, "builtin");
  const focusedApp = {
    id: first.appId,
    windowKinds: workspaceFixture.kinds.map(kind => ({ ...kind, label: kind.id, iconId: "app-window" })),
    namedLayouts: [namedLayout],
  };
  const refreshUi = vi.fn(), dispatch = vi.fn(), reportRefreshFault = vi.fn(), applyNamedLayout = vi.fn();
  const retireWindow = vi.fn(), writeUtilityRegister = vi.fn();
  const core = {
    session: live, sessionRef: { current: live }, hostMode: true, scope: { rootRef: { current: null } },
    focusedProgram: focusedProgramV1({ pluginId: live.pluginId, appId: live.app.id, instanceId: live.instanceId }, first),
    focusedApp, activeSpawnedEntry: first, spawnedWorkspacesRef: { current: store },
    extraWindowCounterRef: { current: 0 }, extraWindowInstancesRef: { current: [] },
    appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en",
    dispatch, refreshUi, reportRefreshFault, noteShellCommand: vi.fn(), uiNamedLayouts: {}, shellLayout: null,
    commitUiPreferenceRef: { current: vi.fn() }, world3dWindowViewRegistry: { retireWindow }, writeUtilityRegister,
  };
  let hook!: ReturnType<typeof useHandleTemplateDropState>;
  function Mounted() {
    hook = useHandleTemplateDropState(core as unknown as Parameters<typeof useHandleTemplateDropState>[0], applyNamedLayout);
    return null;
  }
  render(<Mounted />);
  expect(hook.displayHost.dragOwner).toBe(core.scope.rootRef);
  const ownerKey = hook.displayHost.windowTemplateOwnerKey!;
  const target = workspaceFixture.templateDrop.target as WindowLayoutDropZone;
  hook.handleTemplateDrop({ windowKindId: "table", ownerKey: "other" }, target);
  live.viewState.panelJson = panel(second.id);
  hook.handleTemplateDrop({ windowKindId: "table", ownerKey }, target);
  expect(store.read(first)).toBe(firstBefore);
  expect(store.read(second)).toBe(secondBefore);
  expect(dispatch).not.toHaveBeenCalled();
  expect(refreshUi).not.toHaveBeenCalled();
  live.viewState.panelJson = panel(first.id);
  hook.handleTemplateDrop({ windowKindId: "table", ownerKey }, target);
  expect(reportRefreshFault).not.toHaveBeenCalled();
  expect(store.read(first)?.windows.map(window => window.id)).toContain(workspaceFixture.templateDrop.addedId);
  expect(store.read(second)).toBe(secondBefore);
  expect(core.extraWindowCounterRef.current).toBe(0);
  expect(refreshUi).not.toHaveBeenCalled();
  hook.displayHost.applyNamedLayout(namedLayout.id);
  const retiredId = spawnedWindowInstanceIdV1(first.id, workspaceFixture.templateDrop.addedId);
  expect(retireWindow).toHaveBeenCalledExactlyOnceWith(retiredId);
  expect(writeUtilityRegister).toHaveBeenCalledExactlyOnceWith(retiredId, null, null);
  expect(store.read(first)?.windows.map(window => window.id)).toEqual(workspaceFixture.expected);
  expect(store.read(second)).toBe(secondBefore);
  expect(applyNamedLayout).not.toHaveBeenCalled();
  expect(reportRefreshFault).not.toHaveBeenCalled();
});

const DRAW_KINDS = [
  { id: "draw-main", bodyKey: "draw.canvas" },
  { id: "draw-layers", bodyKey: "draw.layers" },
];
const SPAWNED_ID = "draw-7";

/** 🧩️ Reads the authored source of the whole ShellHost component family as one text, its root first and every other module below it in path order: the host was split into one directory per concern, so a source-text law must read the family, not only the files the root imports (the module-tree reader follows imports below the importer only). */
const readShellHostFamilySourceV1 = (directory: string): string => {
  const files: string[] = [];
  const walk = (current: string): void => {
    for (const entry of readdirSync(current, { withFileTypes: true }).sort((left, right) => (left.name < right.name ? -1 : left.name > right.name ? 1 : 0))) {
      const path = join(current, entry.name);
      if (entry.isDirectory()) { if (entry.name !== "🧪️tests" && entry.name !== "node_modules") walk(path); }
      else if (/\.tsx?$/u.test(entry.name) && path !== join(directory, "🟦️.tsx")) files.push(path);
    }
  };
  walk(directory);
  return [join(directory, "🟦️.tsx"), ...files].map((path) => { const text = readFileSync(path, "utf8"); return text.endsWith("\n") ? text : text + "\n"; }).join("");
};

const shellHostSource = readShellHostFamilySourceV1(join(import.meta.dirname, "..", "..", "🧱️elements", "🏛️ShellHost"));

const windowDescriptor = (id: string, label: string): ModeWindowDescriptor =>
  ({ id, title: label as unknown as ModeWindowDescriptor["title"], iconId: "app-window", fill: true, children: <div data-testid={`body-${id}`}>{label}</div> }) as unknown as ModeWindowDescriptor;

describe("🪟️ spawned window identity", () => {
  it("gives every window kind of a spawned instance its own shell window id", () => {
    expect(spawnedProgramWindowInstancesV1(SPAWNED_ID, DRAW_KINDS)).toEqual([
      { id: "draw-7::draw-main", bodyKey: "draw.canvas", windowKindId: "draw-main" },
      { id: "draw-7::draw-layers", bodyKey: "draw.layers", windowKindId: "draw-layers" },
    ]);
  });

  it("keeps two instances of the same app apart", () => {
    const first = spawnedProgramWindowInstancesV1("draw-1", DRAW_KINDS).map((instance) => instance.id);
    const second = spawnedProgramWindowInstancesV1("draw-2", DRAW_KINDS).map((instance) => instance.id);
    expect(first.some((id) => second.includes(id))).toBe(false);
  });

  it("resolves a window id back to its owning instance, and a session window to none", () => {
    const ids = ["draw-1", "draw-1-extra", "note-3"];
    expect(spawnedIdOfWindowInstanceV1("draw-1::draw-main", ids)).toBe("draw-1");
    expect(spawnedIdOfWindowInstanceV1("draw-1-extra::draw-main", ids)).toBe("draw-1-extra");
    expect(spawnedIdOfWindowInstanceV1("s-home-main", ids)).toBe(null);
  });

  it("hands the guest its OWN window id — the strip that keeps a verb from being dropped", () => {
    expect(spawnedWindowKindOfInstanceV1("draw-1::draw-main", ["draw-1"])).toBe("draw-main");
    expect(guestWindowIdV1("draw-1::draw-main", ["draw-1"])).toBe("draw-main");
    expect(guestWindowIdV1("s-home-main", ["draw-1"])).toBe("s-home-main");
    expect(guestWindowIdV1(null, ["draw-1"])).toBe(undefined);
  });

  const presentEntries = (entries: Readonly<Record<string, string | null | undefined>>): Record<string, string | null> => {
    const present: Record<string, string | null> = {};
    for (const [key, value] of Object.entries(entries)) if (value !== undefined) present[key] = value;
    return present;
  };

  it("scopes the per-window active-utility map to ONE program", () => {
    const shellWide = { "s-home-main": "select", "draw-1::draw-main": "pencil", "note-2::note-main": "bold" };
    expect(guestActiveUtilityByWindowIdV1(shellWide, "draw-1", ["draw-1", "note-2"])).toEqual({ "draw-main": "pencil" });
    expect(guestActiveUtilityByWindowIdV1(shellWide, null, ["draw-1", "note-2"])).toEqual({ "s-home-main": "select" });
  });

  it.each(["en", "de"] as const)("scoped utility projections preserve explicit clears and exclude foreign windows (%s)", (locale) => {
    const validate = new Ajv({ strict: true }).compile(viewContextSchema);
    for (const row of initialUtilityCases.cases) {
      const source = presentEntries(row.activeUtilityByWindowId);
      const scoped = programKeyedEntriesV1("draw-1", source);
      const shellWide = { ...source, ...scoped, "note-2::note-main": "bold" };
      const actual = guestActiveUtilityByWindowIdV1(shellWide, "draw-1", ["draw-1", "note-2"]);
      expect(actual, row.id).toEqual(source);
      const parent = guestActiveUtilityByWindowIdV1(shellWide, null, ["draw-1", "note-2"]);
      expect(parent, row.id).toEqual(source);
      const context = { locale, terminology: "native", activeUtilityByWindowId: actual };
      expect(validate(context), JSON.stringify(validate.errors)).toBe(true);
      expect(parseResolvedPluginViewState(context).activeUtilityByWindowId).toEqual(source);
    }
    expect(validate({ locale, terminology: "native", activeUtilityByWindowId: { canvas: "" } })).toBe(false);
    expect(() => parseResolvedPluginViewState({ locale, terminology: "native", activeUtilityByWindowId: { canvas: "" } })).toThrow();
  });
});

describe("🪟️ focused program", () => {
  const session = { pluginId: "space", instanceId: 1, appId: "s.space.home@1/*#editor" };
  const spawned = { id: SPAWNED_ID, pluginId: "draw", instanceId: 4, appId: "s.draw.drawing@1/*#editor" };

  it("is the spawned instance when one is focused, and the session otherwise", () => {
    expect(focusedProgramV1(session, spawned)).toEqual({ pluginId: "draw", instanceId: 4, appId: spawned.appId, spawnedId: SPAWNED_ID });
    expect(focusedProgramV1(session, null)).toEqual({ pluginId: "space", instanceId: 1, appId: session.appId, spawnedId: null });
    expect(focusedProgramV1(null, null)).toBe(null);
  });

  it("re-seeds on a program change and NOT on a refresh of the same program", () => {
    const focused = focusedProgramV1(session, spawned);
    expect(focusedProgramKeyV1(focused)).toBe(focusedProgramKeyV1(focusedProgramV1(session, { ...spawned })));
    expect(focusedProgramKeyV1(focused)).not.toBe(focusedProgramKeyV1(focusedProgramV1(session, null)));
    expect(focusedProgramKeyV1(focused)).not.toBe(focusedProgramKeyV1(focusedProgramV1(session, { ...spawned, instanceId: 5 })));
  });
});

describe("🪟️ spawned layout seed", () => {
  const declared: WindowLayoutNode = {
    kind: "split",
    axis: "horizontal",
    children: [
      { kind: "stack", activeWindowId: "draw-main", children: [{ kind: "window", windowKindId: "draw-main" }] },
      { kind: "stack", children: [{ kind: "window", windowKindId: "draw-layers" }] },
    ],
  };

  it("renames the app's own declared layout into the instance's window-id namespace", () => {
    const renamed = renameLayoutWindowIdsV1(declared, spawnedLayoutRenameV1(SPAWNED_ID, DRAW_KINDS));
    expect(JSON.stringify(renamed)).toContain("draw-7::draw-main");
    expect(JSON.stringify(renamed)).toContain("draw-7::draw-layers");
    expect((renamed as Extract<WindowLayoutNode, { kind: "split" }>).children[0]).toMatchObject({ activeWindowId: "draw-7::draw-main" });
  });

  it("leaves a leaf the app does not declare alone rather than minting a window", () => {
    const stray: WindowLayoutNode = { kind: "stack", children: [{ kind: "window", windowKindId: "not-a-kind" }] };
    expect(renameLayoutWindowIdsV1(stray, spawnedLayoutRenameV1(SPAWNED_ID, DRAW_KINDS))).toEqual(stray);
  });
});

/** 🪟️ Declared instances, replayed from `🏛️ShellHost/🧫️fixtures/🪟️declared-instances.json`: a program owns the named
 * instances its OWN default layout declares, not only one window per kind (ticket 26/09/23 S15). */
describe("🪟️ spawned declared instances", () => {
  const fixture = declaredInstancesFixture as unknown as {
    readonly spawnedId: string;
    readonly windowKinds: readonly { readonly id: string; readonly bodyKey: string }[];
    readonly layout: Parameters<typeof frameworkLayoutDeclaredInstances>[0];
    readonly declaredInstances: readonly { readonly id: string; readonly windowKindId: string }[];
    readonly guestInstances: readonly { readonly id: string; readonly bodyKey: string; readonly windowKindId: string }[];
    readonly renamedLayoutWindowIds: readonly string[];
  };
  const labelled = fixture.windowKinds.map((kind) => ({ ...kind, label: kind.id }));
  const layoutWindowIds = collectWindowIds;

  it("reads the declared instances off the program's own default layout, skipping undeclared kinds", () => {
    expect(frameworkLayoutDeclaredInstances(fixture.layout, fixture.windowKinds)).toEqual(fixture.declaredInstances);
    expect(frameworkLayoutDeclaredInstances(undefined, fixture.windowKinds)).toEqual([]);
  });

  it("makes every declared instance a window of the program, under the guest's ids and the shell's namespace", () => {
    expect(spawnedGuestWindowInstancesV1(fixture.windowKinds, fixture.declaredInstances)).toEqual(fixture.guestInstances);
    expect(spawnedProgramWindowInstancesV1(fixture.spawnedId, fixture.windowKinds, fixture.declaredInstances)).toEqual(fixture.guestInstances.map((instance) => ({ ...instance, id: spawnedWindowInstanceIdV1(fixture.spawnedId, instance.id) })));
    expect(guestWindowIdV1(spawnedWindowInstanceIdV1(fixture.spawnedId, "puzzle3d-main-top"), [fixture.spawnedId])).toBe("puzzle3d-main-top");
  });

  it("never mints a declared instance that collides with a kind id or names an undeclared kind", () => {
    expect(spawnedGuestWindowInstancesV1(fixture.windowKinds, [{ id: "puzzle3d-catalogue", windowKindId: "puzzle3d-main" }, { id: "x", windowKindId: "nope" }]).map((instance) => instance.id)).toEqual(["puzzle3d-main", "puzzle3d-catalogue"]);
  });

  it("renames the seeded default layout onto the declared instances, leaving a stray leaf alone", () => {
    const seed = resolveFrameworkLayoutSeed(fixture.layout, labelled, EMPTY_APP_LABELS_OVERLAY, "native", "en");
    const renamed = renameLayoutWindowIdsV1(seed.modeLayout, spawnedLayoutRenameV1(fixture.spawnedId, fixture.windowKinds, fixture.declaredInstances));
    expect(layoutWindowIds(renamed)).toEqual(fixture.renamedLayoutWindowIds);
  });

  it("REGRESSION: without the declared instances the Mode renderer prunes every view and the shell is empty", () => {
    const seed = resolveFrameworkLayoutSeed({ root: { kind: "stack", children: [{ kind: "window", windowKindId: "puzzle3d-main", instanceId: "puzzle3d-main-top" }] } } as Parameters<typeof frameworkLayoutDeclaredInstances>[0], labelled, EMPTY_APP_LABELS_OVERLAY, "native", "en");
    const kindOnly = spawnedProgramWindowInstancesV1(fixture.spawnedId, fixture.windowKinds).map((instance) => windowDescriptor(instance.id, instance.windowKindId));
    const legacyLayout = renameLayoutWindowIdsV1(seed.modeLayout, spawnedLayoutRenameV1(fixture.spawnedId, fixture.windowKinds));
    render(<Mode windows={kindOnly} layout={legacyLayout} activeWindowId={layoutWindowIds(legacyLayout)[0]!} />);
    expect(document.querySelector('[data-slot="mode-empty"]')).not.toBe(null);
  });

  it("with the declared instances the Mode renderer mounts every declared view", () => {
    const views = { root: { kind: "stack", children: fixture.declaredInstances.map((instance) => ({ kind: "window", windowKindId: instance.windowKindId, instanceId: instance.id })) } } as Parameters<typeof frameworkLayoutDeclaredInstances>[0];
    const seed = resolveFrameworkLayoutSeed(views, labelled, EMPTY_APP_LABELS_OVERLAY, "native", "en");
    const windows = spawnedProgramWindowInstancesV1(fixture.spawnedId, fixture.windowKinds, fixture.declaredInstances).map((instance) => windowDescriptor(instance.id, instance.windowKindId));
    const layout = renameLayoutWindowIdsV1(seed.modeLayout, spawnedLayoutRenameV1(fixture.spawnedId, fixture.windowKinds, fixture.declaredInstances));
    render(<Mode windows={windows} layout={layout} activeWindowId={spawnedWindowInstanceIdV1(fixture.spawnedId, "puzzle3d-main-perspective")} />);
    expect(document.querySelector('[data-slot="mode-empty"]')).toBe(null);
    const mounted = [...document.querySelectorAll("[data-window-id]")].map((element) => element.getAttribute("data-window-id"));
    expect(mounted).toEqual(fixture.declaredInstances.map((instance) => spawnedWindowInstanceIdV1(fixture.spawnedId, instance.id)));
  });
});

describe("🪟️ the canvas, driven against the real Mode renderer", () => {
  const spawnedWindows = spawnedProgramWindowInstancesV1(SPAWNED_ID, DRAW_KINDS).map((instance) => windowDescriptor(instance.id, instance.windowKindId));
  const hostLayout: WindowLayoutNode = { kind: "stack", activeWindowId: "s-home-main", children: [{ kind: "window", windowKindId: "s-home-main" }] };
  const mountedWindowIds = () => [...document.querySelectorAll("[data-window-id]")].map((element) => element.getAttribute("data-window-id"));

  it("REGRESSION: the host app's layout prunes every spawned window away and the shell is empty", () => {
    render(<Mode windows={spawnedWindows} layout={hostLayout} activeWindowId="s-home-main" />);
    expect(mountedWindowIds()).toEqual([]);
    expect(document.querySelector(`[data-testid="body-${spawnedWindows[0]!.id}"]`)).toBe(null);
    expect(document.querySelector('[data-slot="mode-empty"]')).not.toBe(null);
  });

  it("the spawned program's own seeded layout puts every one of its windows on the canvas", () => {
    const seeded = renameLayoutWindowIdsV1(
      { kind: "stack", activeWindowId: DRAW_KINDS[0]!.id, children: DRAW_KINDS.map((kind) => ({ kind: "window" as const, windowKindId: kind.id })) },
      spawnedLayoutRenameV1(SPAWNED_ID, DRAW_KINDS),
    );
    render(<Mode windows={spawnedWindows} layout={seeded} activeWindowId={spawnedWindows[0]!.id} />);
    expect(document.querySelector('[data-slot="mode-empty"]')).toBe(null);
    expect(mountedWindowIds()).toEqual(spawnedWindows.map((instance) => instance.id));
    expect(document.querySelector(`[data-testid="body-${spawnedWindows[0]!.id}"]`)).not.toBe(null);
  });
});

describe("🪟️ the ShellHost decision sites route through the focused program", () => {
  it("seeds the canvas layout on a focused-program change", () => {
    expect(shellHostSource).toContain("focusedProgramKeyV1(focusedProgram)");
    expect(shellHostSource).toContain("spawnedGuestLayoutToShellV1(focusedSpawnedId, workspace.layout, focusedApp.windowKinds)");
  });

  it("offers the FOCUSED program's window kinds in Display ▸ Windows", () => {
    const display = shellHostSource.slice(shellHostSource.indexOf("const displayHost = useNamedLayoutHost({"));
    expect(display.slice(0, 600)).toContain("windowKinds: focusedApp?.windowKinds");
    expect(display.slice(0, 600)).not.toContain("windowKinds: session?.app.windowKinds");
  });

  it("strips the shell's window namespace before every guest dispatch", () => {
    const { dispatchWindowId, baseDispatchViewState } = buildDispatchViewState({
      targetSession: { app: {}, viewState: {} }, targetSpawnedId: "child", hostWindowId: "child::board",
      spawnedWindows: [{ id: "board", windowKindId: "board", bodyKey: "board" }],
      extraWindowInstancesRef: { current: [] }, identityRef: { current: null }, mountedWindowIds: new Set(["child::board", "board"]),
      activeUtilityByWindowIdRef: { current: { "child::board": "brush", board: "camera" } },
      activeWindowIdRef: { current: "board" }, action: { action: "paint" }, uiLocale: "en", uiTerminology: "native",
    } as never);
    expect(dispatchWindowId).toBe("board");
    expect(baseDispatchViewState.activeUtilityByWindowId).toEqual({ board: "brush" });
    expect(baseDispatchViewState.focusedWindowId).toBeUndefined();
  });

  it("accepts utility and tool activation only from a mounted window of the owner", () => {
    const program = mountedProgramV1({
      session: { instanceId: 7 }, spawnedId: "child", extraInstances: [], mountedWindowIds: new Set(["child::board", "board", "other::board"]),
      spawnedWindows: ["board", "hidden"].map(id => ({ id, windowKindId: id, bodyKey: id })),
    } as never);
    expect(programOfWindowV1("child::board", program)).toMatchObject({ guestWindowId: "board", session: { instanceId: 7 } });
    for (const id of ["board", "other::board", "child::hidden"]) expect(programOfWindowV1(id, program)).toBeUndefined();
  });

  it("retires the spawned instance when its LAST window closes", () => {
    expect(shellHostSource).toContain("const closedSpawnedId = hostMode && panel ? spawnedIdOfWindowInstanceV1(windowId, panel.spawnedApps.map((entry) => entry.id)) : null;");
    expect(shellHostSource).toContain("if (closedSpawned && ownsLastPane()) {");
    expect(shellHostSource).toContain("retirement = await admitProgramRetirementRef.current(");
    expect(shellHostSource).toContain("await retirement.retire(() => {");
  });

  it("subscribes operation completions per spawned instance, not only for the session", () => {
    expect(shellHostSource).toContain("entry.handle.subscribeOperationCompletions(spawned.instanceId, (completion) => {");
    expect(shellHostSource).toContain("spawnedRosterKey");
  });

  it("gives a spawned dispatch its OWN app's mode", () => {
    const app = { id: "draw", modes: [{ id: "edit" }, { id: "view" }], defaultModeId: "view" };
    const primary = { activeModeId: "home", windowId: "home", activeWindowKindId: "landing" };
    expect(spawnedProgramViewStateV1(primary, app)).toEqual({ activeModeId: "view" });
    expect(spawnedProgramViewStateV1(primary, app, "edit")).toEqual({ activeModeId: "edit" });
  });

  it("resolves the board session factory for the FOCUSED program, so a spawned board app gets its own", () => {
    expect(shellHostSource).toContain("resolveAppSurfaceSessionFactory(surfaceSessionFactories ?? [], focusedProgram)");
    const registrations: AppSurfaceSessionFactory[] = [{ kind: "board-2d", pluginId: "puzzle", appId: "s.puzzle.puzzle2d@1/*#editor", create: () => Promise.reject(new Error("not created in this law")) }];
    const home = { pluginId: "space", instanceId: 1, appId: "s.space.home@1/*#editor" };
    const puzzle = { id: "puzzle-3", pluginId: "puzzle", instanceId: 9, appId: "s.puzzle.puzzle2d@1/*#editor" };
    expect(resolveAppSurfaceSessionFactory(registrations, { pluginId: home.pluginId, appId: home.appId, instanceId: home.instanceId })).toBe(null);
    expect(resolveAppSurfaceSessionFactory(registrations, focusedProgramV1(home, puzzle))).toMatchObject({ pluginId: "puzzle", appId: puzzle.appId, instanceId: 9 });
  });

  it("hands keyboard focus to an opened program's active window only while nothing else holds it", () => {
    const attempt = shellHostSource.indexOf("const holder = document.activeElement;");
    expect(attempt, "the focus attempt must still be where this law reads it").toBeGreaterThan(0);
    const effect = shellHostSource.slice(shellHostSource.lastIndexOf("useEffect(", attempt));
    expect(effect.slice(0, 1600)).toContain("if (holder instanceof HTMLElement && holder !== document.body) return;");
    expect(effect.slice(0, 1600)).toContain(`closest<HTMLElement>('[role="tabpanel"]')`);
  });

  it("routes an action to the owning window even when a sibling uses the same controller", () => {
    const child = { ...workspaceFixture.binding, id: "child" };
    const sibling = { ...child, id: "sibling", instanceId: child.instanceId + 1 };
    const app = { id: child.appId, controllerId: "draw", modes: [], windowKinds: [] };
    const routed = resolveDispatchTarget({
      hostMode: true, panel: { spawnedApps: [sibling, child] }, session: { app, viewState: {} },
      loadedPlugins: [{ handle: { pluginId: child.pluginId }, manifest: { apps: [app] } }],
      activeWindowIdRef: { current: "sibling::board" }, spawnedIdsRef: { current: ["sibling", "child"] },
      contributorInstancesRef: { current: new Map() }, action: { action: "paint", args: { windowId: "child::board" }, controllerId: "draw" },
    } as never);
    expect(routed.targetSpawnedId).toBe("child");
    expect(routed.targetSession.instanceId).toBe(child.instanceId);
    expect(routed.hostWindowId).toBe("child::board");
  });

  it("resolves chords against the focused program, not the landing app", () => {
    const keydown = shellHostSource.slice(shellHostSource.indexOf("const handleAppKeydown = useCallback("), shellHostSource.indexOf("useShellKeydown(scope.rootRef"));
    expect(keydown).toContain("const keyApp = focusedApp ?? session.app;");
    expect(keydown).not.toContain("session.app.controllerId");
    expect(keydown).not.toContain("session.app.keybindings");
  });

  it("subscribes operation PROGRESS per spawned instance too, not only for the session", () => {
    expect(shellHostSource).toContain("entry.handle.subscribeOperationProgress(spawned.instanceId,");
    expect(shellHostSource).toContain("entry.handle.subscribeSpawnedJobProgress?.(spawned.instanceId,");
  });

  it("applies every history patch to the program that produced it", () => {
    expect(shellHostSource).toContain("applyHistoryPatch(completion.historyPatch, false, { pluginId: spawned.pluginId, instanceId: spawned.instanceId });");
    expect(shellHostSource).toContain("applyHistoryPatch(response.historyPatch, false, { pluginId: targetSession.pluginId, instanceId: targetSession.instanceId });");
    expect(shellHostSource).toContain("const key = programHistoryKeyV1(owner ?? sessionRef.current);");
  });

  it("reads a history SNAPSHOT through the owner's own plugin handle", () => {
    const snapshot = shellHostSource.slice(shellHostSource.indexOf("const refreshHistorySnapshot = useCallback("));
    expect(snapshot.slice(0, 700)).toContain("entry.handle.pluginId === owner.pluginId");
    expect(snapshot.slice(0, 700)).not.toContain("sessionRef.current?.pluginId");
  });

  it("shows the FOCUSED program's ledger", () => {
    expect(shellHostSource).toContain("const focusedHistoryKey = programHistoryKeyV1(focusedProgram);");
    expect(shellHostSource).toContain("programHistoryProjectionV1(historyStore.get(), focusedHistoryKey, EMPTY_SHELL_HISTORY_PROJECTION_V1)");
  });
});

/** 🧾️ The two-dispatch lag, as a law. Measured live on `:6071` (S7 §2): the shell kept ONE history
 * projection for the whole window, so a spawned program's patches were admitted against the HOST
 * document's cursor and silently dropped until the spawned document's own cursor climbed past it. */
describe("🧾️ a spawned program's ledger is its own", () => {
  type Projection = { readonly cursor: number; readonly entries: Readonly<Record<number, { readonly seq: number }>> };
  const EMPTY: Projection = { cursor: 0, entries: {} };
  const HOST = programHistoryKeyV1({ pluginId: "space", instanceId: 2 });
  const SPAWNED = programHistoryKeyV1({ pluginId: "draw", instanceId: 4 });
  const patchOf = (cursor: number) => ({ cursor, upserts: [{ seq: cursor }] });
  const apply = (patch: { cursor: number; upserts: readonly { seq: number }[] }) => (current: Projection): Projection => ({
    cursor: patch.cursor,
    entries: { ...current.entries, ...Object.fromEntries(patch.upserts.map((entry) => [entry.seq, entry])) },
  });
  /** 🧾️ The host's ledger as the live shell had it when a foreign editor was spawned into the studio. */
  const withHostAtCursor3 = (): Record<string, Projection> => ({ [HOST]: { cursor: 3, entries: { 1: { seq: 1 }, 2: { seq: 2 }, 3: { seq: 3 } } } });

  it("N dispatches on a spawned instance leave N rows in ITS ledger, after each one", () => {
    let projections: Record<string, Projection> = withHostAtCursor3();
    const rowsAfterEachDispatch: number[] = [];
    for (let dispatch = 1; dispatch <= 4; dispatch += 1) {
      const patch = patchOf(dispatch);
      const step = programHistoryProjectionsAfterPatchV1(projections, SPAWNED, EMPTY, (cursor) => historyPatchShouldApplyV1(cursor, patch, false), apply(patch));
      expect(step.applied).toBe(true);
      projections = step.projections as Record<string, Projection>;
      rowsAfterEachDispatch.push(Object.keys(programHistoryProjectionV1(projections, SPAWNED, EMPTY).entries).length);
    }
    expect(rowsAfterEachDispatch).toEqual([1, 2, 3, 4]);
  });

  it("REGRESSION: one shared projection drops every one of those patches — the live two-dispatch lag", () => {
    let shared: Projection = { cursor: 3, entries: { 1: { seq: 1 }, 2: { seq: 2 }, 3: { seq: 3 } } };
    const admitted: boolean[] = [];
    for (let dispatch = 1; dispatch <= 3; dispatch += 1) {
      const patch = patchOf(dispatch);
      const ok = historyPatchShouldApplyV1(shared.cursor, patch, false);
      admitted.push(ok);
      if (ok) shared = apply(patch)(shared);
    }
    expect(admitted).toEqual([false, false, true]);
  });

  it("the host's own ledger is untouched while a spawned program is edited", () => {
    const patch = patchOf(1);
    const step = programHistoryProjectionsAfterPatchV1(withHostAtCursor3(), SPAWNED, EMPTY, (cursor) => historyPatchShouldApplyV1(cursor, patch, false), apply(patch));
    expect(programHistoryProjectionV1(step.projections, HOST, EMPTY).cursor).toBe(3);
    expect(programHistoryProjectionV1(step.projections, SPAWNED, EMPTY).cursor).toBe(1);
  });

  it("a program nothing has been read for projects nothing, not another program's ledger", () => {
    expect(programHistoryProjectionV1(withHostAtCursor3(), SPAWNED, EMPTY)).toBe(EMPTY);
  });

  it("drops the projections of programs that are no longer open", () => {
    const projections = { ...withHostAtCursor3(), [SPAWNED]: { cursor: 2, entries: {} } };
    expect(Object.keys(programHistoryProjectionsRetainedV1(projections, [HOST]))).toEqual([HOST]);
    expect(programHistoryProjectionsRetainedV1(projections, [HOST, SPAWNED])).toBe(projections);
  });

  it("the store applies a patch synchronously, keeps every other program's projection object, and notifies nobody for a no-op", () => {
    const store = createProgramHistoryStoreV1<Projection>();
    store.update(() => withHostAtCursor3());
    const host = programHistoryProjectionV1(store.get(), HOST, EMPTY);
    let notified = 0;
    const unsubscribe = store.subscribe(() => (notified += 1));
    let applied = false;
    const patch = patchOf(1);
    store.update((projections) => {
      const step = programHistoryProjectionsAfterPatchV1(projections, SPAWNED, EMPTY, (cursor) => historyPatchShouldApplyV1(cursor, patch, false), apply(patch));
      applied = step.applied;
      return step.projections;
    });
    expect(applied, "the caller learns at once whether its patch applied").toBe(true);
    expect(notified).toBe(1);
    expect(programHistoryProjectionV1(store.get(), HOST, EMPTY), "the host's projection keeps its object, so a reader of the host re-renders for nothing").toBe(host);
    store.update((projections) => programHistoryProjectionsRetainedV1(projections, [HOST, SPAWNED]));
    expect(notified, "retaining every live program changes nothing").toBe(1);
    unsubscribe();
  });
});

/** 📇️ The agent census — S6 §5.2's fix as an owned value, plus the focus tie-breaker S6 §5.4 named. */
describe("📇️ the agent census", () => {
  const SESSION = { pluginId: "space", appId: "s.space.home", instanceId: 2, windowIds: ["s-home-main"] };
  const SPAWNED = [
    { id: "draw-4", pluginId: "draw", appId: "s.draw.drawing", instanceId: 4, windowIds: ["draw-4::drawing-composite"] },
    { id: "note-5", pluginId: "note", appId: "s.note.note", instanceId: 5, windowIds: ["note-5::note-composite"] },
  ];

  it("is the session PLUS every spawned program", () => {
    const census = spawnedBridgeCensusV1(SESSION, SPAWNED, focusedProgramV1({ pluginId: "space", instanceId: 2, appId: "s.space.home" }, null));
    expect(census.map((entry) => entry.artifactRef)).toEqual(["space:s.space.home:2", "draw:s.draw.drawing:4", "note:s.note.note:5"]);
    expect(census.map((entry) => entry.windowIds)).toEqual([["s-home-main"], ["draw-4::drawing-composite"], ["note-5::note-composite"]]);
  });

  it("marks exactly ONE row focused, and it is the program that owns the canvas", () => {
    const focused = focusedProgramV1({ pluginId: "space", instanceId: 2, appId: "s.space.home" }, { id: "note-5", pluginId: "note", instanceId: 5, appId: "s.note.note" });
    const census = spawnedBridgeCensusV1(SESSION, SPAWNED, focused);
    expect(census.filter((entry) => entry.focused).map((entry) => entry.artifactRef)).toEqual(["note:s.note.note:5"]);
  });

  it("does not confuse two instances of the same plugin", () => {
    const twins = [
      { id: "draw-4", pluginId: "draw", appId: "s.draw.drawing", instanceId: 4, windowIds: [] },
      { id: "draw-9", pluginId: "draw", appId: "s.draw.drawing", instanceId: 9, windowIds: [] },
    ];
    const focused = focusedProgramV1(null, { id: "draw-9", pluginId: "draw", instanceId: 9, appId: "s.draw.drawing" });
    expect(spawnedBridgeCensusV1(null, twins, focused).filter((entry) => entry.focused).map((entry) => entry.instanceId)).toEqual(["9"]);
  });

  it("is published focused-first, which is the identity the DOM carries", () => {
    expect(shellHostSource).toContain("spawnedBridgeCensusV1(");
    expect(shellHostSource).toContain("sort((left, right) => Number(right.focused) - Number(left.focused))");
    expect(shellHostSource).toContain("data-semio-artifact-id={agentBridgeInstances[0]?.artifactRef}");
  });
});

describe("🚫️ a program the shell cannot open is refused on screen, never dropped", () => {
  it("names every reason in English and German, with the program's own label", () => {
    for (const reason of Object.keys(SPAWN_PROGRAM_REFUSAL_LABELS_V1) as (keyof typeof SPAWN_PROGRAM_REFUSAL_LABELS_V1)[]) {
      const en = spawnProgramRefusalNoticeTextV1(reason, "raster", "en");
      const de = spawnProgramRefusalNoticeTextV1(reason, "raster", "de");
      expect(en).toContain("raster");
      expect(de).toContain("raster");
      expect(de).not.toBe(en);
      expect(spawnProgramRefusalCodeV1(reason)).toBe(`shell.spawnProgram.${reason}`);
    }
    for (const reason of Object.keys(SPAWN_PROGRAM_REFUSAL_LABELS_V1) as (keyof typeof SPAWN_PROGRAM_REFUSAL_LABELS_V1)[]) {
      const label = SPAWN_PROGRAM_REFUSAL_LABELS_V1[reason];
      expect(spawnProgramRefusalNoticeTextV1(reason, "raster", "fr")).toBe(`${label.en.replace("{program}", "raster")} | ${label.de.replace("{program}", "raster")}`);
    }
  });

  it("REGRESSION: spawnProgram catches a failed guest instantiation and has no silent return", () => {
    const start = shellHostSource.indexOf("const spawnProgram = useCallback(");
    const body = shellHostSource.slice(start, shellHostSource.indexOf("[loadedPlugins, session, updateSpacePanel, hostApp]", start));
    expect(body).toContain('if (!pluginEntry) return refuse("program-not-installed");');
    expect(body).toContain('if (!owner) return refuse("session-not-ready");');
    expect(body).toContain('return refuse("open-failed", openError);');
    expect(body).toContain('showTransientNoticeRef.current(spawnProgramRefusalNoticeTextV1(reason, program.breadcrumb.join(" · "), uiLocaleRef.current)');
    expect(body).not.toMatch(/if \(!pluginEntry \|\| !session\) return;/u);
  });
});

describe("🪟️ a spawned program's window bodies are read under the key they were requested by", () => {
  it("keys a window body by its WINDOW id, never its body key, when the two differ", () => {
    const cache: UiRefreshCache = new Map();
    const request = buildUiRefreshRequest({ kind: "full" }, [{ id: "dag-main", bodyKey: "dag.main" }], [], {} as never, cache);
    expect(request?.windows?.map((window) => window.key)).toEqual(["dag-main"]);
    applyUiRefreshResponseToCache(cache, { windows: [{ key: "dag-main", hash: "h1", value: { marker: 1 } }] } as never);
    expect(cache.get("window:dag-main")?.value).toEqual({ marker: 1 });
    expect(cache.get("window:dag.main")).toBeUndefined();
  });

  it("REGRESSION: a spawned refresh pass reads the refresh cache by window id, the key `buildUiRefreshRequest` sends and the guest echoes", () => {
    const start = shellHostSource.indexOf("const refreshSpawnedUiPass = useCallback(");
    const body = shellHostSource.slice(start, shellHostSource.indexOf("[toolRegisters, publishContributions, uiLocale, uiTerminology]", start));
    expect(start).toBeGreaterThan(-1);
    expect(body).toContain("buildUiRefreshRequest({ kind: \"full\" }, windowKinds, panelTabLeaves, fullViewState, cache)");
    expect(body).toContain("(cache.get(`window:${kind.id}`)?.value as BuiltNode | undefined) ?? pendingWindowUiNode()");
    expect(body).not.toContain("cache.get(`window:${kind.bodyKey}`)");
  });
});

describe("🪐️ the space the user is in reaches every render that shows it", () => {
  it("renders the hub workspace's active space from state written by every route and session change, never from a ref", () => {
    expect(shellHostSource).toContain("activeSpaceId={openSpaceId}");
    expect(shellHostSource).not.toContain("activeSpaceId={openSpaceIdRef.current}");
    expect(shellHostSource.match(/openSpaceIdRef\.current = /gu) ?? []).toHaveLength(1);
    expect(shellHostSource).toContain("const { overlay, sessionRoute: route } = shellSessionRouteV1(shellUri, sessionRouteRef.current);");
  });

  it("keeps applying the route the hub overlay sits over, so a session replaced under `/hub` returns to its space", () => {
    const start = shellHostSource.indexOf("const { overlay, sessionRoute: route } = shellSessionRouteV1(shellUri, sessionRouteRef.current);");
    const effect = shellHostSource.slice(start, shellHostSource.indexOf("}, [applyShellUri,", start));
    expect(start).toBeGreaterThan(-1);
    expect(effect).toContain("setHubWorkspaceOpen(overlay);");
    expect(effect).toContain("requestSessionRoute(route);");
    expect(effect).not.toMatch(/if \(overlay[^)]*\) return;/u);
    expect(shellHostSource).toContain('navigateHistory(sessionRouteRef.current ?? "/");');
  });
});

/** 🧩️ A contributions install's re-arm addresses the RECEIVER, replayed from
 * `🏛️ShellHost/🧫️fixtures/🧩️contributions-receiver.json`: in `s` the primary is Home, and a spawned generation3d's
 * `flowEvalTick` re-arm dispatched under Home's app was refused by the guest and swallowed — its preview never left
 * "Computing 0/1 (0%)" (measured 2026-09-28, ticket 26/09/23 slice S19). */
describe("🧩️ contributions receiver session", () => {
  const { live, cases } = contributionsReceiverFixture as unknown as {
    live: Parameters<typeof contributionsReceiverSessionV1>[1];
    cases: readonly { id: string; receiver: Parameters<typeof contributionsReceiverSessionV1>[0]; expect: { appId: string; viewState: Record<string, unknown> } }[];
  };
  for (const row of cases) {
    it(row.id, () => {
      const target = contributionsReceiverSessionV1(row.receiver, live);
      expect(target.pluginId).toBe(row.receiver.pluginId);
      expect(target.instanceId).toBe(row.receiver.instanceId);
      expect(target.app.id).toBe(row.expect.appId);
      expect(target.viewState).toEqual(row.expect.viewState);
    });
  }

  it("uses workspace mode only for the exact receiver binding", () => {
    const receiver = cases[1]!.receiver;
    const binding = { pluginId: receiver.pluginId, appId: receiver.app.id, instanceId: receiver.instanceId };
    expect(contributionsReceiverSessionV1(receiver, live, { binding, activeModeId: "edit" }).viewState.activeModeId).toBe("edit");
    for (const mismatch of [{ ...binding, pluginId: "other" }, { ...binding, appId: "other" }, { ...binding, instanceId: binding.instanceId + 1 }]) {
      expect(contributionsReceiverSessionV1(receiver, live, { binding: mismatch, activeModeId: "edit" }).viewState.activeModeId).toBe("graph");
    }
  });

  it("the live shell dispatches an install's effects through the receiver, never a primary-derived target", () => {
    expect(shellHostSource).toContain("const target = lease ? receiver : contributionsReceiverSessionV1(receiver, live, workspace);");
    expect(shellHostSource).toContain("applyHostEffects(deferredEffects, target, { kind: \"full\" }, captureProgramEffectOwner(target))");
    expect(shellHostSource).not.toContain("{ ...live, pluginId: deferredPluginId, instanceId: deferredInstanceId }");
    expect(shellHostSource).not.toMatch(/dispatchDeferredEffects[\s\S]{0,600}\.catch\(\(error\) => undefined\)/u);
  });
});

it("retargets a Workflow node through both roles while keeping its single document owner", async () => {
  const fixture = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures", "👁️mounted-role", "🔣️.json"), "utf8"));
  const node: SpawnedAppEntry = fixture.node;
  const scope = { spaceId: fixture.spaceId, documentId: fixture.documentId };
  const documentOwner = (instanceId: number) => ({ clientInstanceId: `client-${instanceId}`, plugin: node.pluginId, session: { instanceId } });
  const attachments = new Map([[fixture.documentId, documentOwner(node.instanceId)]]);
  let current = node;
  let panel = buildSpacePanelState([node, fixture.sibling], "catalogue", node.id);
  for (const { role, appId, instanceId } of fixture.switches) {
    const archived = { ref: { ...scope, schema: fixture.schema }, operations: ["artifact-mutation"] };
    const next = await prepareDocumentSurfaceV1({
      current: () => panel.spawnedApps[0] === current,
      capture: async () => archived,
      create: async () => ({ appId, instanceId }),
      restore: async (_target, archive) => expect(archive).toEqual(archived),
      attach: async (target) => {
        expect(panel.spawnedApps[0]).toBe(current);
        const previous = documentOwner(current.instanceId);
        const opening = { runtimeKey: fixture.documentId, plugin: node.pluginId, instanceId: target.instanceId, background: false };
        const successor = documentOwner(target.instanceId);
        expect(parkDocumentOpeningReplacementV1({ ...opening, predecessorClientInstanceId: null }, attachments, successor)).toBeNull();
        expect(parkDocumentOpeningReplacementV1({ ...opening, predecessorClientInstanceId: "retired-client" }, attachments, successor)).toBeNull();
        const admitted = { ...opening, predecessorClientInstanceId: previous.clientInstanceId };
        const tentative = parkDocumentOpeningReplacementV1(admitted, attachments, successor)!;
        expect(settleDocumentOpeningReplacementV1(attachments, tentative, false)).toEqual([]);
        expect(attachments.get(fixture.documentId)).toEqual(previous);
        const parked = parkDocumentOpeningReplacementV1(admitted, attachments, successor)!;
        expect(settleDocumentOpeningReplacementV1(attachments, parked, true)).toEqual([[fixture.documentId, previous]]);
        expect(attachments.get(fixture.documentId)).toEqual(successor);
      },
      release: async () => { throw new Error("The mounted successor should succeed"); },
    });
    const predecessor = current;
    const background = buildSpacePanelState(panel.spawnedApps, panel.activePanelTab, fixture.sibling.id);
    expect(replaceSpawnedSurfaceV1(background, predecessor, next.appId, next.instanceId).activeSpawnedId).toBe(fixture.sibling.id);
    panel = replaceSpawnedSurfaceV1(panel, current, next.appId, next.instanceId);
    current = panel.spawnedApps[0];
    expect(panel.activeSpawnedId).toBe(node.id);
    expect(panel.spawnedApps[1]).toBe(fixture.sibling);
    expect(replaceSpawnedSurfaceV1(panel, predecessor, next.appId, next.instanceId)).toBe(panel);
    const owners = [{ session: { pluginId: current.pluginId, app: { id: next.appId }, instanceId: next.instanceId }, scope }];
    const mounted = windowDocumentScopeV1(owners, current);
    const attributes = windowIdentityAttributesV1({ app: current.appId, role, instance: current.instanceId, window: `${node.id}::main`, kind: "main", document: mounted });
    const valid = new Ajv().compile({
      type: "object",
      required: ["data-surface-role", "data-surface-space-id", "data-surface-document-id"],
      properties: {
        "data-surface-role": { const: role },
        "data-surface-space-id": { const: scope.spaceId },
        "data-surface-document-id": { const: scope.documentId },
      },
    });
    expect(valid(attributes)).toBe(true);
  }
});


it.each(modeToolTransitions)("preserves the primary app tool through a mode change for $name", ({ active, destination }) => {
  const app = { id: "drawing", controllerId: "drawing", modes: [{ id: "edit", tools: ["brush"] }, { id: "view", tools: ["inspect"] }], windowKinds: [] };
  let current = { pluginId: "draw", instanceId: 7, app, viewState: { activeModeId: "edit", activeToolId: active ?? undefined } };
  const sessionRef = { current };
  const toolRegisters = createToolRegistersV1();
  const tool = toolRegisters.forApp(focusedProgramKeyV1(focusedProgramV1({ pluginId: current.pluginId, appId: app.id, instanceId: current.instanceId }, null)));
  tool.write(active, null);
  const dispatch = vi.fn((event: { type: string; value?: unknown }) => {
    if (event.type === "SET_SESSION" && typeof event.value === "function") {
      current = event.value(current);
      sessionRef.current = current;
    }
  });
  const writeToolRegister = vi.fn();
  const core = { scope: { rootRef: { current: null } }, toolRegisters, writeToolRegister,
    shellStateRef: { get current() { return { pluginRuntime: { session: sessionRef.current }, layout: { extraWindowInstances: [] } }; } },
  };
  const props = { core, session: current, sessionRef, loadedPluginsRef: { current: [] }, focusedSpawnedId: null, dispatch, refreshUi: vi.fn(async () => {}), reportRefreshFault: vi.fn(), appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en", uiKeybindingOverrides: {}, extraWindowInstancesRef: { current: [] }, extraWindowCounterRef: { current: 0 }, canGoForward: false, canGoUp: false, goForward: vi.fn(), goUp: vi.fn() };
  function Harness() { const { applyModeChange } = useApplyNamedLayoutState(props as never); return <button onClick={() => applyModeChange(destination)}>Switch mode</button>; }
  const view = render(<Harness />);
  fireEvent.click(view.getByRole("button", { name: "Switch mode" }));
  expect(current.viewState.activeModeId).toBe(destination);
  expect(new Ajv().validate({ const: active }, tool.read().value)).toBe(true);
  expect(current.viewState.activeToolId ?? null).toBe(active);
  expect(writeToolRegister).not.toHaveBeenCalled();
});

it("uses the current app tool when a queued primary mode update is applied", () => {
  const app = { id: "drawing", controllerId: "drawing", modes: [{ id: "edit", tools: ["brush"] }, { id: "view", tools: ["inspect"] }], windowKinds: [] };
  const session = { pluginId: "draw", instanceId: 7, app, viewState: { activeModeId: "edit", activeToolId: "brush" } };
  const toolRegisters = createToolRegistersV1();
  const tool = toolRegisters.forApp(focusedProgramKeyV1(focusedProgramV1({ pluginId: session.pluginId, appId: app.id, instanceId: session.instanceId }, null)));
  tool.write("brush", null);
  const dispatch = vi.fn();
  const core = { scope: { rootRef: { current: null } }, toolRegisters, writeToolRegister: vi.fn(),
    shellStateRef: { current: { pluginRuntime: { session }, layout: { extraWindowInstances: [] } } },
  };
  const props = { core, session, sessionRef: { current: session }, loadedPluginsRef: { current: [] }, focusedSpawnedId: null, dispatch, refreshUi: vi.fn(async () => {}), reportRefreshFault: vi.fn(), appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en", uiKeybindingOverrides: {}, extraWindowInstancesRef: { current: [] }, extraWindowCounterRef: { current: 0 }, canGoForward: false, canGoUp: false, goForward: vi.fn(), goUp: vi.fn() };
  function Harness() { const { applyModeChange } = useApplyNamedLayoutState(props as never); return <button onClick={() => applyModeChange("view")}>Switch mode</button>; }
  const view = render(<Harness />);
  fireEvent.click(view.getByRole("button", { name: "Switch mode" }));
  const update = dispatch.mock.calls.find(([event]) => event.type === "SET_SESSION")![0].value;
  tool.write("inspect", null);
  const result = update(session);
  expect(result.viewState.activeModeId).toBe("view");
  expect(result.viewState.activeToolId).toBe("inspect");
  expect(tool.read().value).toBe("inspect");
  expect(core.writeToolRegister).not.toHaveBeenCalled();
});

it("changes the focused spawned mode from the control and keyboard without touching either app tool", () => {
  const first = { ...workspaceFixture.binding, label: "First", breadcrumb: [] };
  const second = { ...first, id: "second", instanceId: 4 };
  const layout = workspaceFixture.layout as WindowLayoutNode;
  if (layout.kind === "window") throw new Error("Expected a panel layout");
  const app = { id: first.appId, defaultModeId: "view", modes: [{ id: "view", tools: ["inspect"] }, { id: "edit", tools: ["fill"] }], windowKinds: workspaceFixture.kinds.map(kind => ({ ...kind, label: kind.id })), defaultLayout: { root: layout }, namedLayouts: [] };
  const store = new SpawnedWorkspaceStoreV1();
  store.seed(first, { kind: "ephemeral", slotId: first.id }, layout, app.windowKinds, "view");
  store.seed(second, { kind: "ephemeral", slotId: second.id }, layout, app.windowKinds, "view");
  const primary = { pluginId: "shell", instanceId: 0, app: { id: "home", modes: [{ id: "home" }] }, viewState: { activeModeId: "home", panelJson: JSON.stringify(buildSpacePanelState([first, second], "display", first.id)) } };
  const dispatch = vi.fn(), refreshUi = vi.fn();
  const toolRegisters = createToolRegistersV1();
  const firstTool = toolRegisters.forApp(focusedProgramKeyV1(focusedProgramV1(null, first)));
  const secondTool = toolRegisters.forApp(focusedProgramKeyV1(focusedProgramV1(null, second)));
  firstTool.write("fill", null);
  secondTool.write("brush", null);
  const core = { scope: { rootRef: { current: null } }, toolRegisters, activeToolIdRef: { current: "fill" }, spawnedWorkspacesRef: { current: store }, world3dWindowViewRegistry: { retireWindow: vi.fn() }, writeUtilityRegister: vi.fn(), writeToolRegister: vi.fn((id: string | null, generation: number | null, cell = firstTool) => cell.write(id, generation)) };
  const props = { core, session: primary, sessionRef: { current: primary }, loadedPluginsRef: { current: [{ handle: { pluginId: first.pluginId }, manifest: { apps: [app] } }] }, focusedSpawnedId: first.id, dispatch, refreshUi, reportRefreshFault: vi.fn(), appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en", uiKeybindingOverrides: { "ui.shell.mode.next": "ctrl+shift+9" }, extraWindowInstancesRef: { current: [] }, extraWindowCounterRef: { current: 0 }, canGoForward: false, canGoUp: false, goForward: vi.fn(), goUp: vi.fn() };
  const modeResult = vi.fn();
  function Harness() {
    const { applyModeChange } = useApplyNamedLayoutState(props as never);
    return <>
      <button onClick={() => modeResult(applyModeChange("edit"))}>Edit</button>
      <button onClick={() => modeResult(applyModeChange("edit", second.id))}>Other</button>
      <button onClick={() => modeResult(applyModeChange("edit", "closed"))}>Closed</button>
    </>;
  }
  const view = render(<Harness />);
  fireEvent.click(view.getByRole("button", { name: "Edit" }));
  expect(store.read(first)?.activeModeId).toBe("edit");
  expect(store.read(second)?.activeModeId).toBe("view");
  expect(primary.viewState.activeModeId).toBe("home");
  expect(dispatch.mock.calls.some(([event]) => event.type === "SET_SESSION")).toBe(false);
  expect(refreshUi).not.toHaveBeenCalled();
  fireEvent.keyDown(document, { key: "9", code: "Digit9", ctrlKey: true, shiftKey: true });
  expect(store.read(first)?.activeModeId).toBe("view");
  expect(firstTool.read().value).toBe("fill");
  fireEvent.click(view.getByRole("button", { name: "Other" }));
  expect(store.read(second)?.activeModeId).toBe("edit");
  const generation = store.read(second)?.generation;
  fireEvent.click(view.getByRole("button", { name: "Other" }));
  expect(store.read(second)?.generation).toBe(generation);
  fireEvent.click(view.getByRole("button", { name: "Closed" }));
  const admission = { type: "array", items: false, prefixItems: [{ const: true }, { const: true }, { const: true }, { const: false }], minItems: 4, maxItems: 4 };
  expect(new Ajv2020().compile(admission)(modeResult.mock.calls.map(([result]) => result))).toBe(true);
  expect(secondTool.read().value).toBe("brush");
  expect(firstTool.read().value).toBe("fill");
  expect(core.writeToolRegister).not.toHaveBeenCalled();
});

it.each(paneLifetime.targets)("refreshes its own panes during a primary mode switch for %s", async (target) => {
  const layout = (windows: readonly string[]): WindowLayoutNode => ({
    kind: "split", axis: "horizontal", children: windows.map(windowKindId => ({ kind: "stack", activeWindowId: windowKindId, children: [{ kind: "window", windowKindId }] })),
  });
  const firstLayout = layout(paneLifetime.first);
  const secondLayout = layout(paneLifetime.second);
  const authored = !target.endsWith("without-authored-layout");
  const app = {
    id: "document", controllerId: "document", defaultModeId: "edit",
    modes: [{ id: "edit" }, { id: "inspect", layoutId: authored ? "inspection" : undefined }],
    defaultLayout: authored ? { root: firstLayout } : undefined,
    namedLayouts: authored ? [{ id: "inspection", layout: { root: secondLayout } }] : [],
    windowKinds: paneLifetime.first.map(id => ({ id, label: id, bodyKey: id })),
  };
  const initial = { pluginId: "draw", instanceId: 7, app, viewState: { activeModeId: "edit" } };
  const sessionRef = { current: initial };
  const hosted = target.startsWith("primary-in-background");
  const displayed = { current: hosted ? layout(["another", "program"]) : firstLayout };
  const parked = { current: { layout: firstLayout, activeWindowId: paneLifetime.first[0] } };
  const retired: string[] = [];
  const mounts = createWindowMountRegistryV1();
  mounts.reconcile(new Set(collectWindowIds(displayed.current)));
  const mountBefore = mounts.current;
  const dispatch = vi.fn((event: { type: string; value?: unknown; windowIds?: readonly string[] }) => {
    if (event.type === "SET_SESSION" && typeof event.value === "function") sessionRef.current = event.value(sessionRef.current);
    if (event.type === "WINDOWS_RETIRED") retired.push(...event.windowIds!);
    if (event.type === "SET_SHELL_LAYOUT") displayed.current = event.value as WindowLayoutNode;
  });
  const core = {
    scope: { rootRef: { current: null } }, toolRegisters: createToolRegistersV1(),
    effectiveModeLayoutRef: displayed, sessionLayoutBeforeSpawnRef: parked, mountedWindowOwnersRef: mounts,
    shellStateRef: { get current() { return { pluginRuntime: { session: sessionRef.current }, layout: { shellLayout: displayed.current, extraWindowInstances: [] } }; } },
    world3dWindowViewRegistry: { retireWindow: vi.fn() }, writeUtilityRegister: vi.fn(),
  };
  const refreshUi = vi.fn(async () => {});
  const props = { core, session: initial, sessionRef, loadedPluginsRef: { current: [] }, focusedSpawnedId: hosted ? "other" : null, dispatch, refreshUi, reportRefreshFault: vi.fn(), appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en", uiKeybindingOverrides: {}, extraWindowInstancesRef: { current: [] }, extraWindowCounterRef: { current: 0 }, canGoForward: false, canGoUp: false, goForward: vi.fn(), goUp: vi.fn() };
  function Harness() { const { applyModeChange } = useApplyNamedLayoutState(props as never); return <button onClick={() => applyModeChange("inspect", null)}>Inspect</button>; }
  const view = render(<Harness />);
  fireEvent.click(view.getByRole("button", { name: "Inspect" }));
  expect(sessionRef.current.viewState.activeModeId).toBe("inspect");
  const expectedRetirements = authored ? paneLifetime.retired : [];
  expect(new Ajv().validate({ const: expectedRetirements }, retired)).toBe(true);
  expect(core.world3dWindowViewRegistry.retireWindow.mock.calls.flat()).toEqual(expectedRetirements);
  expect([...mounts.current]).toEqual([...mountBefore].filter(([id]) => !expectedRetirements.includes(id)));
  const result = hosted ? parked.current.layout : displayed.current;
  expect([...collectWindowIds(result)]).toEqual(authored ? paneLifetime.second : paneLifetime.first);
  if (hosted) expect([...collectWindowIds(displayed.current)]).toEqual(["another", "program"]);
  await Promise.resolve();
  expect(refreshUi).toHaveBeenCalledExactlyOnceWith(sessionRef.current, { kind: "full" }, []);
});

type OwnerCase = readonly [string, string, string[], string | null, string, string[], string[], boolean, boolean, boolean];
type BindingRow = readonly [string, string, string, number, string];
const ownerCases = ownerRows as unknown as OwnerCase[];
const ownerBinding = ([id, pluginId, appId, instanceId, label]: BindingRow) => ({ id, pluginId, appId, instanceId, label });

describe("program owner identity laws", () => {
  it.each(ownerCases)("matches the SQL longest-owner oracle: %s", (_name, key, roster, expected, programId, removed, liveWindowIds, retired, replaced, stale) => {
    const db = new DatabaseSync(":memory:");
    try {
      const longest = db.prepare("select value as id from json_each(?) where substr(?, 1, length(value) + 2) = (value || '::') order by length(value) desc limit 1").get(JSON.stringify(roster), key) as { id: string } | undefined;
      expect(longest?.id ?? null).toBe(expected);
      expect(spawnedIdOfWindowInstanceV1(key, roster)).toBe(expected);
      expect(windowKeyRetiredV1(key, { windowIds: removed, programIds: [programId], roster })).toBe(retired);
      expect(ownedByReplacedInstanceV1(key, { programId, liveWindowIds, roster })).toBe(replaced);
      expect(staleAfterReplacementV1(key, { programId, liveWindowIds, roster })).toBe(stale);
    } finally { db.close(); }
  });

  it.each(bindingRows)("matches the SQL binding retirement oracle: $name", ({ prior: before, next: after, expired, sameKey }) => {
    const prior = (before as unknown as BindingRow[]).map(ownerBinding), next = (after as unknown as BindingRow[]).map(ownerBinding);
    const db = new DatabaseSync(":memory:");
    try {
      const found = db.prepare(`select previous.key as position from json_each(?) as previous where not exists (select 1 from json_each(?) as live where live.value -> '$.id' = previous.value -> '$.id' and live.value -> '$.pluginId' = previous.value -> '$.pluginId' and live.value -> '$.appId' = previous.value -> '$.appId' and live.value -> '$.instanceId' = previous.value -> '$.instanceId') order by previous.key`).all(JSON.stringify(prior), JSON.stringify(next)) as { position: number }[];
      expect(found.map(row => row.position)).toEqual(expired);
      const retired = retiredBindingsV1(prior, next);
      expect(retired).toEqual(expired.map(index => prior[index]));
      retired.forEach((value, index) => expect(value).toBe(prior[expired[index]!]));
      expect(bindingRosterKeyV1(prior) === bindingRosterKeyV1(next)).toBe(sameKey);
    } finally { db.close(); }
  });
});
