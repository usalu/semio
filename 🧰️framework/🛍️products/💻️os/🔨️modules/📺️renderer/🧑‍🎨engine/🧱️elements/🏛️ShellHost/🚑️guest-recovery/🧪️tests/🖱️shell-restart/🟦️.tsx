import type { ShellDialogV1 } from "../../../🗨️dialog-origin/🟦️.ts";
/** 🖱️ The shell's recovery as a mounted hook: a guest that dies in the middle of a drag leaves every window, no captured pointer and no open load; a restart that ends without windows restores the default layout and says so.
 * What else a dead instance can trap: its dialog and menus, typed text, a running load or export, a rearranged second window, and a document not yet written or being saved.
 * @see ../../🪝️hook/🟦️.tsx */
import { act } from "react";
import * as React from "react";
import { DatabaseSync } from "node:sqlite";
import Ajv from "ajv";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pendingWindowUiNode, windowLayoutWindowIdsV1 } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";

const runtime = vi.hoisted(() => ({ lost: null as null | ((shard: number, lost: readonly { pluginId: string; instanceId: number }[]) => void) }));
const storage = vi.hoisted(() => ({ folder: null as unknown }));
vi.mock("../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts", () => ({ sharedBrowserFolderV1: () => storage.folder }));
vi.mock("../../../../🔌️PluginRuntime/🟦️.tsx", async (original) => ({
  ...(await original<object>()),
  onPluginInstancesLost: (listener: NonNullable<typeof runtime.lost>) => {
    runtime.lost = listener;
    return () => {};
  },
  setPluginRecoveringV1: () => {},
}));

import { overlayReducer, pluginRuntimeReducer, shellLayoutReducer } from "../../../../🐚️Shell/♻️slice-reducers/🟦️.ts";
import { programHistoryProjectionsWithLoadV1 } from "../../../../🛠️ShellHelpers/🔩️plumbing/🟦️.ts";
import { createDocumentLoadGateV1 } from "../../../⏳️document-load-gate/🟦️.ts";
import { createOperationDocumentLoadsV1 } from "../../../🏁️operation-settle/🟦️.ts";
import { windowHostEventHandlersV1 } from "../../../📨️window-invocation/🟦️.ts";
import { liveInstanceWindowFaultV1 } from "../../../🩺️fault/🟦️.ts";
import { publishWindowBodiesV1, createBuiltNodeStoreCacheV1, windowUiBodiesV1 } from "../../../🧱️built-node-stores/🟦️.ts";
import { autosaveReleaseV1, releasedDocumentsV1 } from "../../../🗂️local-documents/🟦️.ts";
import { CanvasTextEditV1Field } from "../../../../📐️Canvas2dHost/🔤️text-edit/🟦️.tsx";
import { drainSegmentedMediaExport, SEGMENTED_DOWNLOAD_MARKER_PREFIX } from "../../../../📤️SegmentedDownload/🟦️.ts";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "../../../../../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";
import { browserFolderV1, BROWSER_DATA_DIR, type BrowserDocumentHeadV1 } from "../../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { GuestRecoveryNotice, useGuestRecovery } from "../../🪝️hook/🟦️.tsx";
import { documentsForShellV1 } from "../../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import committed from "../../🧫️fixtures/📚️committed-edits/🔣️.json";
import committedSchema from "../../🧬️schema/📚️committed-edits/🔣️.json";
import { handleDocumentEventMessage } from "../../../🧵️backbone-worker/📬️document-event-messages/🟦️.ts";
import { GuestUnwrittenEditsV1, guestEditReplaysV1, guestLayoutReseedsV1, guestRecoveryTextV1, guestSuccessorsV1 } from "../../🟦️.ts";

const windowKinds = [{ id: "plan", label: "Plan", bodyKey: "plan" }, { id: "world", label: "World", bodyKey: "world" }];
const app = { id: "editor", controllerId: "editor", windowKinds, namedLayouts: [], defaultLayout: undefined, modes: [{ id: "edit" }], defaultModeId: "edit", panelTabs: [] };

function shell(locale: "en" | "de") {
  let state = {
    plugin: { session: { pluginId: "bim", instanceId: 1, app, viewState: {} } as never, error: null as string | null, sessionFault: null },
    overlays: { searchOpen: false, findOpen: false, dialogs: [] as readonly ShellDialogV1[] },
    layout: { shellLayout: null as never, activeWindowId: "world" as string | null, recentWindowIds: ["world"], extraWindowInstances: [] as never[] },
  };
  const listeners = new Set<() => void>(), captured = new Map<Element, Set<number>>(), events: string[] = [], notices: string[] = [];
  let history: Record<string, never> = {};
  const sessionRef = { current: state.plugin.session as { instanceId: number } | null };
  const dispatch = (action: never) => {
    state = { plugin: pluginRuntimeReducer(state.plugin as never, action) as never, layout: shellLayoutReducer(state.layout as never, action) as never, overlays: overlayReducer(state.overlays as never, action) as never };
    sessionRef.current = state.plugin.session;
    for (const listener of listeners) listener();
  };
  let created = 1, admitted: Promise<void> = Promise.resolve();
  const handle = { pluginId: "bim", createApp: async () => (await admitted, (created += 1)), destroyApp: async () => {}, readAppDocumentIdentity: async () => ({ parent_document_id: "house" }) };
  const entry = { plugin: handle, session: { pluginId: "bim", instanceId: 1, app }, documentId: "house", clientInstanceId: "first", scope: { spaceId: "s", documentId: "house" }, openingReference: {}, persistenceBindings: [] };
  const sessions = new Map<string, unknown>([["house", entry]]);
  const operationDocumentLoads = createOperationDocumentLoadsV1();
  const documentLoadGateRef = { current: createDocumentLoadGateV1() };
  const historyStore = { get: () => history, update: (change: (current: typeof history) => typeof history) => void (history = change(history)), subscribe: () => () => {} };
  const menu = { current: null as unknown };
  const layoutSeedKeyRef = { current: "bim:editor:1" as string | null }, layoutCarryRef = { current: null as string | null };
  const loaded: unknown[] = [];
  const core = {
    layoutSeedKeyRef, layoutCarryRef,
    setShellContextMenu: (value: unknown) => void (menu.current = value),
    sessionRef, dispatch, historyStore, operationDocumentLoads, documentLoadGateRef,
    openDocumentSessionsRef: { current: sessions }, spawnedWorkspacesRef: { current: {} }, refreshUiRef: { current: async () => {} },
    loadedPluginsRef: { current: [{ handle, manifest: { pluginId: "bim", apps: [app] } }] }, loadDocumentArchive: async (_handle: unknown, instanceId: number, archive: unknown) => (loaded.push({ instanceId, archive }), true),
    uiLocaleRef: { current: locale }, uiTerminologyRef: { current: "native" }, extraWindowInstancesRef: { current: [] },
    shellStateRef: { get current() { return { overlays: state.overlays, windowUi: { appLabelsOverlay: { windowKindLabels: {} } } }; } },
    showTransientNoticeRef: { current: (text: string) => void notices.push(text) },
  };
  const openDocument = async () => {
    sessions.set("house", { ...entry, session: { ...entry.session, instanceId: created }, clientInstanceId: "second" });
    return {};
  };
  const holdCreation = () => {
    let admit!: () => void;
    admitted = new Promise((resolve) => (admit = resolve));
    return admit;
  };
  return { menu, layoutSeedKeyRef, layoutCarryRef, loaded, holdCreation, entry, core, dispatch, events, notices, sessions, captured, operationDocumentLoads, documentLoadGateRef, historyStore, openDocument, read: () => state, subscribe: (listener: () => void) => (listeners.add(listener), () => void listeners.delete(listener)) };
}

const mounted = new Set<() => Promise<void>>();

async function mount(world: ReturnType<typeof shell>, content?: (windowId: string, instanceId: number) => React.ReactNode) {
  const scope = createShellScope({ shellId: "restart", storage: window.localStorage as never, initialLocale: "en" });
  const core = { ...world.core, documents: documentsForShellV1(scope.rootRef) };
  function Shell() {
    const state = React.useSyncExternalStore(world.subscribe, world.read);
    const recovery = useGuestRecovery(core as never, world.openDocument as never, (key) => void world.sessions.delete(key), () => {});
    const shown = state.layout.shellLayout === null ? windowKinds.map((kind) => kind.id) : [...windowLayoutWindowIdsV1(state.layout.shellLayout)];
    return (
      <div data-shell-id="restart" ref={scope.rootRef as never}>
        <GuestRecoveryNotice recovery={recovery} locale="en" />
        {state.plugin.error ? (
          <p role="alert">{state.plugin.error}</p>
        ) : (
          shown.map((id) => (
            <div key={`${(state.plugin.session as { instanceId: number }).instanceId}:${id}`} data-window-focus-boundary="" data-id={id} tabIndex={0} {...windowHostEventHandlersV1("editor", id, (action) => void world.events.push((action.args as { kind: string }).kind), () => false)}>
              {content?.(id!, (state.plugin.session as { instanceId: number }).instanceId)}
            </div>
          ))
        )}
      </div>
    );
  }
  const container = document.body.appendChild(document.createElement("div"));
  const root = createRoot(container);
  await act(async () => root.render(<ShellScopeProvider scope={scope}><Shell /></ShellScopeProvider>));
  const windows = () => [...container.querySelectorAll<HTMLElement>("[data-window-focus-boundary]")].map((element) => element.dataset.id);
  const lose = async () => {
    await act(async () => {
      runtime.lost!(0, [{ pluginId: "bim", instanceId: 1 }]);
      await vi.advanceTimersByTimeAsync(0);
    });
  };
  const unmount = async () => {
    if (!mounted.delete(unmount)) return;
    await act(async () => root.unmount());
    container.remove();
  };
  mounted.add(unmount);
  return { container, windows, lose, unmount };
}

describe("guest recovery in the mounted shell", () => {
  it("downloads the stopped browser document through its stored file owner", async () => {
    const scope = createShellScope({ shellId: "stored-recovery", storage: window.localStorage as never, initialLocale: "en" });
    const container = document.body.appendChild(document.createElement("div"));
    const root = createRoot(container);
    const raw = vi.fn(async () => new Uint8Array([9]));
    const pending = Promise.withResolvers<void>();
    const download = vi.fn(() => pending.promise);
    const recovery = { phase: "stopped" as const, unsaved: true, appId: "draw", retry: vi.fn(), copy: raw, storedBackup: download };
    try {
      await act(async () => root.render(
        <ShellScopeProvider scope={scope}>
          <div data-shell-id="stored-recovery" ref={scope.rootRef as never}>
            <GuestRecoveryNotice recovery={recovery} locale="en" />
          </div>
        </ShellScopeProvider>,
      ));
      const buttons = [...container.querySelectorAll("button")];
      const button = buttons.find(item => item.textContent?.trim() === "Download the stored file");
      expect(button).toBeDefined();
      await act(async () => {
        button!.click();
        button!.click();
      });
      expect(download).toHaveBeenCalledOnce();
      expect(button!.disabled).toBe(true);
      expect(button!.getAttribute("aria-busy")).toBe("true");
      await act(async () => pending.resolve());
      expect(button!.disabled).toBe(false);
      await act(async () => button!.click());
      expect(download).toHaveBeenCalledTimes(2);
      expect(raw).not.toHaveBeenCalled();
      expect(buttons.some(item => item.textContent?.trim() === "Save a copy")).toBe(false);
    } finally {
      await act(async () => root.unmount());
      container.remove();
    }
  });

  const prototype = HTMLElement.prototype as unknown as Record<string, unknown>;
  let captured: Map<Element, Set<number>>;
  beforeEach(() => {
    Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });
    vi.useFakeTimers();
    captured = new Map();
    prototype.setPointerCapture = function (this: Element, id: number) { (captured.get(this) ?? captured.set(this, new Set()).get(this)!).add(id); };
    prototype.hasPointerCapture = function (this: Element, id: number) { return this.isConnected && captured.get(this)?.has(id) === true; };
    prototype.releasePointerCapture = function (this: Element, id: number) {
      if (!captured.get(this)?.delete(id)) return;
      this.dispatchEvent(Object.assign(new Event("lostpointercapture", { bubbles: true }), { pointerId: id }));
    };
  });
  afterEach(async () => {
    for (const unmount of [...mounted]) await unmount();
    vi.restoreAllMocks();
    vi.useRealTimers();
    delete prototype.setPointerCapture;
    delete prototype.hasPointerCapture;
    delete prototype.releasePointerCapture;
  });

  it.each([true, false])("brings every window back after the guest dies in the middle of a drag, with no captured pointer and no open load (the trapped turn raised a window fault: %s)", async (faulted) => {
    const world = shell("en");
    const view = await mount(world);
    const pane = view.container.querySelector<HTMLElement>('[data-id="world"]')!;
    await act(async () => {
      pane.dispatchEvent(Object.assign(new Event("pointerdown", { bubbles: true }), { pointerId: 1 }));
      pane.setPointerCapture(1);
      pane.dispatchEvent(Object.assign(new Event("pointermove", { bubbles: true }), { pointerId: 1 }));
    });
    world.operationDocumentLoads.begin("bim", { instanceId: 1, operation: 7n, generation: 1n }, () => true);
    world.documentLoadGateRef.current.begin("bim", 1);
    world.historyStore.update((projections) => programHistoryProjectionsWithLoadV1(projections, "bim#1", { completed: 0, total: 1 }) as never);
    const trap = liveInstanceWindowFaultV1(new Error("injected trap"), undefined, () => false)!;
    if (faulted) await act(async () => world.dispatch({ type: "SET_ERROR", value: trap.message, fault: trap } as never));
    expect(view.windows()).toEqual(faulted ? [] : ["plan", "world"]);

    await view.lose();

    expect(view.windows()).toEqual(["plan", "world"]);
    expect(guestSuccessorsV1.current(world.core.loadedPluginsRef.current[0]!.handle, 1)).toBe(2);
    expect(view.container.querySelector('[role="alert"]')).toBeNull();
    expect(pane.hasPointerCapture(1)).toBe(false);
    expect(world.operationDocumentLoads.snapshot()).toEqual([]);
    expect(world.documentLoadGateRef.current.loading("bim", 1)).toBe(false);
    expect(Object.values(world.historyStore.get() as Record<string, { reprojection: unknown }>).map((projection) => projection.reprojection)).toEqual([null]);
    await act(async () => void view.container.querySelector<HTMLElement>('[data-id="world"]')!.dispatchEvent(new FocusEvent("focusout", { bubbles: true })));
    expect(world.events).toEqual([]);
    await view.unmount();
  });

  it.each(["en", "de"] as const)("restores the default layout and says so in %s when a restart ends without windows", async (locale) => {
    const world = shell(locale);
    const view = await mount(world);
    await act(async () => world.dispatch({ type: "SET_SHELL_LAYOUT", value: { kind: "stack", children: [] } } as never));
    expect(view.windows()).toEqual([]);

    await view.lose();
    await act(async () => void (await vi.advanceTimersByTimeAsync(5_000)));

    expect(view.windows()).toEqual(["plan", "world"]);
    expect(world.notices.at(-1)).toBe(guestRecoveryTextV1(locale).layoutRestored);
    expect(guestRecoveryTextV1("en").layoutRestored).not.toBe(guestRecoveryTextV1("de").layoutRestored);
    await view.unmount();
  });

  it("leaves the layout alone when the windows are there after a restart", async () => {
    const world = shell("en");
    const view = await mount(world);
    const layout = { kind: "stack", children: [{ kind: "window", windowKindId: "world" }] };
    await act(async () => world.dispatch({ type: "SET_SHELL_LAYOUT", value: layout } as never));
    await view.lose();
    await act(async () => void (await vi.advanceTimersByTimeAsync(5_000)));
    expect(world.read().layout.shellLayout).toEqual(layout);
    expect(world.notices).toEqual([guestRecoveryTextV1("en").restarted]);
    await view.unmount();
  });

  it.each([
    ["the program's dialog", { openingId: 7, dialogId: "export", origin: { pluginId: "bim", appId: app.id, controllerId: app.controllerId, sessionInstanceId: 1, document: null } }, null],
    ["a dialog of another program", { openingId: 7, dialogId: "export", origin: { pluginId: "draw", appId: app.id, controllerId: app.controllerId, sessionInstanceId: 1, document: null } }, 7],
  ] as const)("closes the menus and the palette even when the program stops for good, and %s only if it is its own", async (_name, dialog, open) => {
    const world = shell("en");
    world.core.loadedPluginsRef.current[0]!.handle.createApp = async () => {
      throw new Error("still dead");
    };
    vi.spyOn(console, "error").mockImplementation(() => {});
    const view = await mount(world);
    world.menu.current = { x: 1, y: 1, items: [] };
    await act(async () => {
      world.dispatch({ type: "OPEN_DIALOG", value: dialog } as never);
      world.dispatch({ type: "SET_SEARCH_OPEN", value: true } as never);
      world.dispatch({ type: "SET_FIND_OPEN", value: true } as never);
    });

    await view.lose();

    expect(view.container.querySelector("[data-semio-edit-guard]")?.getAttribute("data-semio-edit-guard")).toBe("stopped");
    expect(guestSuccessorsV1.current(world.core.loadedPluginsRef.current[0]!.handle, 1)).toBeNull();
    expect(world.read().overlays.dialogs.at(-1)?.openingId ?? null).toBe(open);
    expect(world.menu.current).toBeNull();
    expect(world.read().overlays).toMatchObject({ searchOpen: false, findOpen: false });
    await view.unmount();
  });

  it("drops the text being typed with its field, holds keys only while restarting and gives the next field the keyboard", async () => {
    const world = shell("en");
    const sent: string[] = [];
    const surface = { current: null as HTMLElement | null };
    const camera = { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} };
    const view = await mount(world, (id, instanceId) =>
      id !== "plan" ? <input aria-label="entry" /> : instanceId !== 1 ? null : <CanvasTextEditV1Field edit={{ x: 0, y: 0, text: "Room", multiline: false, name: "label" }} camera={camera as never} surface={surface} onAction={(action) => void sent.push(action)} />,
    );
    const typing = view.container.querySelector("textarea")!;
    expect(document.activeElement).toBe(typing);
    const press = () => {
      const event = new KeyboardEvent("keydown", { key: "w", bubbles: true, cancelable: true });
      document.activeElement!.dispatchEvent(event);
      return event.defaultPrevented;
    };
    const admit = world.holdCreation();

    await view.lose();
    expect(press()).toBe(true);
    expect(document.activeElement).toBe(view.container.querySelector("[data-semio-edit-guard]"));
    await act(async () => {
      admit();
      await vi.advanceTimersByTimeAsync(0);
    });

    expect(press()).toBe(false);
    expect(view.container.querySelector("textarea")).toBeNull();
    expect(view.container.querySelector("[data-semio-edit-guard]")).toBeNull();
    expect(sent).toEqual([]);
    const entry = view.container.querySelector("input")!;
    entry.focus();
    expect(document.activeElement).toBe(entry);
    const cache = createBuiltNodeStoreCacheV1();
    const before = windowUiBodiesV1({}, publishWindowBodiesV1(cache, "bim:editor:1", [["plan", { ...pendingWindowUiNode(), component: { type: "text", value: "Kitchen", emphasize: null } as never }]]));
    const after = windowUiBodiesV1(before, publishWindowBodiesV1(cache, "bim:editor:2", [["plan", undefined]]));
    expect(after.plan!.store).not.toBe(before.plan!.store);
    await view.unmount();
  });

  it("ends a load that waits to be cancelled and takes the next load of the new instance", async () => {
    const world = shell("en");
    const view = await mount(world);
    const operation = { instanceId: 1, operation: 7n, generation: 1n };
    const running = world.operationDocumentLoads.begin("bim", operation, () => true)!;
    const cancelled = world.operationDocumentLoads.cancel("bim", operation);

    await view.lose();

    expect(running.signal.aborted).toBe(true);
    await expect(cancelled).resolves.toBe("cancelled");
    expect(world.operationDocumentLoads.snapshot()).toEqual([]);
    expect(world.operationDocumentLoads.begin("bim", { ...operation, instanceId: 2 }, () => true)).toBeDefined();
    await view.unmount();
  });

  it("abandons the file of an export the dead instance was streaming and streams the next one", async () => {
    const written: number[] = [], ends: string[] = [];
    const shellAbort = new AbortController();
    const sinkFactory = async () => ({ write: async (chunk: Uint8Array) => void written.push(...chunk), close: async () => void ends.push("closed"), abort: async () => void ends.push("aborted") });
    const stream = (chunks: (Uint8Array | Error | undefined)[]) =>
      drainSegmentedMediaExport("house.ifc", "application/x-step", "1", `${SEGMENTED_DOWNLOAD_MARKER_PREFIX}identity`, async () => {
        const next = chunks.shift();
        if (next instanceof Error) throw next;
        return next;
      }, { signal: shellAbort.signal, sinkFactory });
    await expect(stream([new Uint8Array([1]), new Error("no actor for instance 1")])).rejects.toThrow("no actor");
    await stream([new Uint8Array([2]), undefined]);
    expect(ends).toEqual(["aborted", "closed"]);
    expect(written).toEqual([1, 2]);
  });

  it("keeps a second window where the author put it", async () => {
    const world = shell("en");
    const layout = { kind: "split", axis: "vertical", children: [{ kind: "stack", children: [{ kind: "window", windowKindId: "world" }] }, { kind: "stack", children: [{ kind: "window", windowKindId: "plan", instanceId: "plan-1" }] }] };
    world.core.refreshUiRef.current = async (session?: { pluginId: string; instanceId: number }) => {
      if (!session) return;
      const key = `${session.pluginId}:editor:${session.instanceId}`;
      if (guestLayoutReseedsV1(world.layoutSeedKeyRef.current, world.layoutCarryRef.current, key)) world.dispatch({ type: "SET_SHELL_LAYOUT", value: null } as never);
      world.layoutSeedKeyRef.current = key;
    };
    const view = await mount(world);
    await act(async () => world.dispatch({ type: "SET_SHELL_LAYOUT", value: layout } as never));
    const before = view.windows();

    await view.lose();

    expect(world.read().layout.shellLayout).toEqual(layout);
    expect(view.windows()).toEqual(before);
    expect(guestLayoutReseedsV1("bim:editor:2", null, "draw:editor:3")).toBe(true);
    await view.unmount();
  });

  const archive = encodeDocumentArchiveBytes({ parent_pack: new Uint8Array([1]), parent_spr: new Uint8Array([2]), members: [] });
  const local = (world: ReturnType<typeof shell>, more: Record<string, unknown>) => ({ ...world.entry, scope: undefined, persistenceBindings: [{ kind: "folder", path: "houses" }], heldArchive: archive, ...more });

  it("gives the new instance a local document with the edits that were not written yet", async () => {
    const world = shell("en");
    const unwritten = new GuestUnwrittenEditsV1();
    unwritten.sent(new Uint8Array([9]));
    world.sessions.set("house", local(world, { unwritten, pendingMutations: 1 }));
    const view = await mount(world);

    await view.lose();

    expect(world.loaded).toHaveLength(1);
    expect(world.loaded[0]).toMatchObject({ instanceId: 2 });
    expect(world.sessions.get("house")).toMatchObject({ clientInstanceId: "second" });
    expect(guestEditReplaysV1.edits("house")).toEqual([new Uint8Array([9])]);
    expect(world.notices).toEqual([guestRecoveryTextV1("en").restarted]);
    expect(view.container.querySelector("[data-semio-edit-guard]")).toBeNull();
    await view.unmount();
  });

  it("never gives a copy's unwritten edits to the original, which carries the same document id", async () => {
    const world = shell("en");
    const entryOf = (key: string, more: Record<string, unknown> = {}) => local(world, { documentId: "house", persistenceBindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key }], ...more });
    const unwritten = new GuestUnwrittenEditsV1();
    unwritten.sent(new Uint8Array([7]));
    world.sessions.set("house", entryOf("copy", { unwritten, pendingMutations: 1 }));
    world.openDocument = async () => null as never;
    const view = await mount(world);
    await view.lose();

    const open = async (key: string) => {
      const received: Uint8Array[] = [], entry = entryOf(key, { clientInstanceId: key, readBack: { absent: async () => {} }, persistence: { writable: false } });
      world.sessions.set("house", entry);
      handleDocumentEventMessage({ openDocumentSessionsRef: { current: world.sessions }, receiveDocumentBackbone: (_key: string, _entry: unknown, edit: Uint8Array) => void received.push(edit), failDocumentBackbone: () => {}, message: { kind: "event", documentId: "house", clientInstanceId: key, event: { kind: "documentArchiveAbsent" } } } as never);
      await act(async () => void (await vi.advanceTimersByTimeAsync(0)));
      return received;
    };
    expect(await open("original")).toEqual([]);
    expect(await open("copy")).toEqual([new Uint8Array([7])]);
    await view.unmount();
  });

  it("finds the document of a save that had let go of its autosave when the guest died", async () => {
    const world = shell("en");
    const autosaved = local(world, { documentId: "draft", heldArchive: undefined }) as never;
    const reopened: unknown[] = [];
    world.sessions.set("draft", autosaved);
    const save = autosaveReleaseV1({
      open: () => autosaved,
      key: () => "draft",
      hold: (session: { heldArchive?: Uint8Array }, held) => void (session.heldArchive = held),
      released: releasedDocumentsV1,
      close: async () => void world.sessions.delete("draft"),
      reopen: async (session) => void reopened.push(session),
    });
    await save.release(archive);
    world.sessions.delete("house");
    world.openDocument = async () => (world.sessions.set("draft", local(world, { documentId: "draft", clientInstanceId: "second" })), {});
    world.core.loadedPluginsRef.current[0]!.handle.readAppDocumentIdentity = async () => ({ parent_document_id: "draft" });
    const view = await mount(world);

    await view.lose();
    await act(async () => void (await save.restore()));

    expect(world.loaded).toMatchObject([{ instanceId: 2 }]);
    expect(world.sessions.get("draft")).toMatchObject({ clientInstanceId: "second" });
    expect(reopened).toEqual([]);
    expect(view.container.querySelector("[data-semio-edit-guard]")).toBeNull();
    await view.unmount();
  });

  const memoryFolder = () => {
    const heads = new Map<string, BrowserDocumentHeadV1>(), archives = new Map<string, Uint8Array>();
    return browserFolderV1({
      records: { head: async (key) => heads.get(key), heads: async () => [...heads.values()], archive: async (key) => archives.get(key), commit: async (head, bytes) => void (heads.set(head.key, head), archives.set(head.key, bytes)), remove: async () => {}, removeIfUnchanged: async () => false, append: async () => {}, events: async () => [] },
      locks: undefined,
      channel: { post: () => {}, listen: () => () => {} },
      now: () => 1,
    });
  };
  const bytesOf = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
  const archiveOf = (edits: readonly string[]) => encodeDocumentArchiveBytes({ parent_pack: bytesOf(edits.length), parent_spr: bytesOf(edits), members: [] });
  const editsOf = (bytes: Uint8Array) => JSON.parse(new TextDecoder().decode(new Uint8Array(decodeDocumentArchiveBytes(bytes).parent_spr))) as string[];

  it.each(committed.cases)("loses no committed edit of a document kept in the browser, and undo still works: $name", async ({ written, unwritten, held }) => {
    expect(new Ajv({ strict: true }).compile(committedSchema)(committed)).toBe(true);
    vi.stubGlobal("fetch", async () => new Response(null, { status: 404 }));
    const folder = memoryFolder(), path = `${BROWSER_DATA_DIR}/os/autosave/bim-editor`, stored = archiveOf(written);
    storage.folder = folder;
    await folder.request(`/semio-backbone?uri=${encodeURIComponent(`folder://${path}`)}&documentId=sketch`, { method: "PUT", body: stored.slice().buffer }, "first");

    const world = shell("en"), guests = new Map<number, string[]>();
    const onTheWay = new GuestUnwrittenEditsV1();
    for (const edit of unwritten) onTheWay.sent(bytesOf(edit));
    const sketch = { ...world.entry, documentId: "sketch", scope: undefined, persistenceBindings: [{ kind: "folder", path }], heldArchive: held ? stored : undefined, unwritten: onTheWay, pendingMutations: unwritten.length };
    world.sessions.clear();
    world.sessions.set("sketch", sketch);
    world.core.loadedPluginsRef.current[0]!.handle.readAppDocumentIdentity = async () => ({ parent_document_id: "sketch" });
    world.core.loadDocumentArchive = async (_handle: unknown, instanceId: number, archive: unknown) => (guests.set(instanceId, editsOf(encodeDocumentArchiveBytes(archive as never))), true);
    world.openDocument = async () => {
      if (!guests.has(2)) guests.set(2, editsOf((await folder.read(`${path}\nsketch`))!));
      world.sessions.set("sketch", { ...sketch, session: { ...sketch.session, instanceId: 2 }, clientInstanceId: "second" });
      guestEditReplaysV1.deliver("sketch", (edit) => void guests.get(2)!.push(JSON.parse(new TextDecoder().decode(edit)) as string));
      return {};
    };
    const view = await mount(world);

    await view.lose();

    const log = new DatabaseSync(":memory:");
    log.exec("CREATE TABLE edit(seq INTEGER PRIMARY KEY, name TEXT)");
    for (const name of [...written, ...unwritten]) log.prepare("INSERT INTO edit(name) VALUES (?)").run(name);
    const expected = () => (log.prepare("SELECT name FROM edit ORDER BY seq").all() as { name: string }[]).map((row) => row.name);
    expect(view.container.querySelector("[data-semio-edit-guard]")).toBeNull();
    expect(guests.get(2)).toEqual(expected());
    const heldBySuccessor: Uint8Array[] = [];
    world.sessions.set("sketch", { ...(world.sessions.get("sketch") as typeof sketch), persistence: { held: (bytes: Uint8Array) => heldBySuccessor.push(bytes) } });
    handleDocumentEventMessage({ openDocumentSessionsRef: { current: world.sessions }, message: { kind: "event", documentId: "sketch", clientInstanceId: "second", event: { kind: "documentArchiveHeld", archive: stored } } } as never);
    expect(heldBySuccessor).toEqual([stored]);
    expect(guestEditReplaysV1.edits("sketch")).toEqual(unwritten.map(bytesOf));
    await guestEditReplaysV1.confirm("sketch", async (edits) => edits.map((_, index) => index), () => true);
    guests.get(2)!.pop();
    log.exec("DELETE FROM edit WHERE seq = (SELECT max(seq) FROM edit)");
    expect(guests.get(2)).toEqual(expected());
    vi.unstubAllGlobals();
    await view.unmount();
  });
});
