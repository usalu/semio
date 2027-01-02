// #region 🧲️Header
/** 🤏️ `🖥️Board2dHost` multi-touch laws, driven with real `PointerEvent`s through a stub board
 * session: two contacts pinch the camera and pan it, the single-pointer lane goes quiet for the whole
 * gesture, and exactly ONE `setCamera` dispatch settles at the end (never one per move). */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { act, cleanup, render, waitFor } from "@semio-tech/ui-react/test";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import { createVersionedRegisterV1, inputActionWindowV1, inputActionWithWindowV1 } from "../../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";
import { inputBarrierForRootV1 } from "../../../🚦️input-order/🟦️.ts";
import { windowInputReadersV1 } from "../../../🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import { beginActiveInput, WindowActiveUtilityContext, WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import utilityCases from "../🧫️fixtures/window-utility.json";
import Ajv from "ajv";
import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ActionDescriptor, ComponentSceneHostProps, UiComponentSceneNode } from "@semio-tech/framework";
import { Board2dHost } from "../../🟦️.tsx";
import { BOARD_2D_ZOOM_BOUNDS, board2dPinchCamera } from "../../📍️drop-and-camera/🟦️.ts";
import { BoardSessionFactoryContext, createBoardPeerScope } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import surfacePinchFixture from "@semio-tech/framework-os/modules/renderer/engine/testing/fixtures/surface-pinch.json";
import { type Board2dWasmSession } from "@semio-tech/framework/canvas/react-renderer";
import contextMenuSelection from "../🧫️fixtures/context-menu-selection.json";
import contextMenuResponses from "../🧫️fixtures/context-menu-responses.json";
import contextMenuSelectionCustody from "../🧫️fixtures/context-menu-selection-custody.json";
import contextMenuKeyboard from "../🧫️fixtures/context-menu-keyboard.json";
import deleteMenu from "../delete-shortcut.json";
import outlineOwnership from "../🧫️fixtures/outline-ownership.json";
// #endregion 🔌️Adapters

// #region 🧪️Harness
type StubCamera = { x: number; y: number; zoom: number };

/** 🧪️ The seam this suite replaces: a board wasm session reduced to the camera it owns plus a call log,
 * so a gesture's effect is readable without a GPU. */
function createStubSession(): Board2dWasmSession & { readonly calls: string[]; readonly camera: StubCamera } {
  const camera: StubCamera = { x: 0, y: 0, zoom: 1 };
  const calls: string[] = [];
  const noop = () => {};
  const session = {
    calls,
    camera,
    attach_canvas: async () => undefined,
    setSize: noop,
    renderFrame: noop,
    loadBoardSnapshotJson: () => true,
    syncDescriptorJson: noop,
    setKindCatalogsJson: noop,
    setCamera: (x: number, y: number, zoom: number) => {
      calls.push("setCamera");
      Object.assign(camera, { x, y, zoom });
    },
    setCameraSilent: (x: number, y: number, zoom: number) => {
      calls.push("setCameraSilent");
      Object.assign(camera, { x, y, zoom });
    },
    setSelectionIdsJson: noop,
    setCanvasThemeJson: noop,
    pointerDownScreen: () => calls.push("pointerDownScreen"),
    pointerMoveScreen: () => calls.push("pointerMoveScreen"),
    pointerUpScreen: () => calls.push("pointerUpScreen"),
    pointerCancelScreen: () => calls.push("pointerCancelScreen"),
    pointerLeaveScreen: () => calls.push("pointerLeaveScreen"),
    cancelAreaSelect: () => {
      calls.push("cancelAreaSelect");
      return true;
    },
    wheelScreen: () => calls.push("wheelScreen"),
    drainEventsJson: () => "[]",
    cameraJson: () => JSON.stringify(camera),
    gpuReady: () => true,
    free: noop,
  } as unknown as Board2dWasmSession & { readonly calls: string[]; readonly camera: StubCamera };
  return session;
}

function boardSceneNode(): UiComponentSceneNode {
  return {
    controllerId: "controller",
    surfaceId: "surface",
    board2d: {
      snapshotJson: JSON.stringify({ nodes: [], edges: [] }),
      cameraJson: JSON.stringify({ x: 0, y: 0, zoom: 1 }),
      glyphCatalogsJson: "{}",
      selectionJson: "[]",
      interactive: true,
      selectionMethod: "rectangle",
      gridSnapEnabled: false,
      gridFactor: 1,
      suggestionOffset: 0,
      brushWeightsJson: "{}",
      placementCompatibilityJson: "{}",
      lodMode: "automatic",
    },
  } as unknown as UiComponentSceneNode;
}

function pointer(type: string, pointerId: number, clientX: number, clientY: number): PointerEvent {
  return new PointerEvent(type, { bubbles: true, cancelable: true, pointerId, clientX, clientY, pointerType: "touch", button: 0, buttons: 1 });
}

/** 🧪️ jsdom gives every element a zero-sized layout box; the host measures its canvas to map client
 * pixels to surface pixels, so both the rect and the container size are pinned to one 800×600 viewport. */
function stubLayout(container: HTMLElement): void {
  for (const element of [container, ...Array.from(container.querySelectorAll("*"))] as HTMLElement[]) {
    element.getBoundingClientRect = () => ({ x: 0, y: 0, top: 0, left: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON: () => ({}) }) as DOMRect;
    Object.defineProperty(element, "clientWidth", { configurable: true, value: 800 });
    Object.defineProperty(element, "clientHeight", { configurable: true, value: 600 });
  }
}

function utilityWindow(surfaceId: string, scene?: string) {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const cell = createVersionedRegisterV1<string | null>(null);
  const readers = windowInputReadersV1(cell, createVersionedRegisterV1<string | null>(null));
  const value = { surfaceId, utilityId: undefined, read: readers.readWindowUtility, readTool: readers.readTool };
  return { scope, cell, value, scene };
}

async function mountBoard(session: Board2dWasmSession, contextMenu?: {
  selection: readonly string[];
  snapshot?: object;
  request?: ComponentSceneHostProps["requestContextMenu"];
}, owner?: ReturnType<typeof utilityWindow>) {
  const actions: { action: string; args?: unknown; window?: string }[] = [];
  const factory = { pluginId: "test", appId: "test", instanceId: 1, create: async () => session, scope: createBoardPeerScope() };
  const onAction = (descriptor: ActionDescriptor) => {
    const action = contextMenu ? inputActionWithWindowV1(descriptor, "board-right") : descriptor;
    actions.push({ action: action.action, args: action.args, window: inputActionWindowV1(action, null) ?? undefined });
  };
  const board = (node: UiComponentSceneNode) => createElement(WindowInstanceIdContext.Provider, { value: contextMenu ? "board-right" : null }, createElement(BoardSessionFactoryContext.Provider, { value: factory }, createElement(Board2dHost, { node, onAction, requestContextMenu: contextMenu?.request })));
  const base = boardSceneNode();
  const initialNode = owner?.scene ? { ...base, board2d: { ...base.board2d!, activeUtility: owner.scene } } : base;
  const node = contextMenu ? { ...initialNode, board2d: { ...initialNode.board2d!, snapshotJson: contextMenu.snapshot ? JSON.stringify(contextMenu.snapshot) : initialNode.board2d!.snapshotJson, selectionJson: JSON.stringify(contextMenu.selection) } } : initialNode;
  const view = render(owner ? <ShellScopeProvider scope={owner.scope}><WindowActiveUtilityContext.Provider value={owner.value}>{board(node)}</WindowActiveUtilityContext.Provider></ShellScopeProvider> : board(node));
  const canvas = view.container.querySelector("canvas")!;
  stubLayout(view.container as HTMLElement);
  await new Promise<void>((resolve) => setTimeout(resolve, 0));
  act(() => {});
  return {
    canvas,
    actions,
    resyncSnapshot: (snapshotJson: string, selectionJson = node.board2d!.selectionJson): void => view.rerender(board({ ...node, board2d: { ...node.board2d!, snapshotJson, selectionJson } })),
  };
}

/** 🧪️ Dispatches a batch of pointer events inside ONE React update transaction. */
function pointerBatch(dispatch: () => void): void {
  act(dispatch);
}
// #endregion 🧪️Harness

// #region 🤏️PinchLaws
beforeEach(() => { vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null); });

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("board window utility", () => {
  it.each(utilityCases)("reads $surface at press and Tab after $writes", async ({ surface, scene, writes, expected, cycle }) => {
    const owner = utilityWindow(surface, scene);
    const session = createStubSession();
    const set = vi.fn();
    const next = vi.fn(() => true);
    session.setActiveUtility = set;
    session.brushCycleCandidate = next;
    const { canvas } = await mountBoard(session, undefined, owner);
    await waitFor(() => expect(set).toHaveBeenLastCalledWith(scene ?? "select"));
    act(() => { for (const value of writes) owner.cell.write(value, null); });
    expect(canvas.closest("[data-board-active-utility]")?.getAttribute("data-board-active-utility")).toBe(expected);
    if (surface === "surface") expect(set).toHaveBeenLastCalledWith(expected);
    act(() => {
      canvas.dispatchEvent(pointer("pointerdown", 11, 80, 90));
      canvas.dispatchEvent(pointer("pointerup", 11, 80, 90));
      canvas.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true }));
    });
    expect(set).toHaveBeenLastCalledWith(expected);
    expect(next).toHaveBeenCalledTimes(Number(cycle));
  });

  it("replays a released press with the committed utility", async () => {
    const owner = utilityWindow("surface");
    const session = createStubSession();
    session.setActiveUtility = value => { session.calls.push(value); };
    const { canvas } = await mountBoard(session, undefined, owner);
    const end = beginActiveInput(owner.cell);
    let resolve!: (outcome: { kind: string }) => void;
    const command = new Promise<{ kind: string }>(done => { resolve = done; });
    inputBarrierForRootV1(owner.scope.rootRef).track("setActiveUtility", "user", command);
    session.calls.length = 0;
    act(() => {
      canvas.dispatchEvent(pointer("pointerdown", 11, 80, 90));
      canvas.dispatchEvent(pointer("pointerup", 11, 80, 90));
    });
    expect(session.calls).toEqual([]);
    await act(async () => { owner.cell.write("brush", null); end(); resolve({ kind: "applied" }); await command; });
    await waitFor(() => expect(session.calls.filter(call => call !== "setCameraSilent")).toEqual(["brush", "pointerDownScreen", "pointerUpScreen"]));
  });
});

describe("board context menu during a pending selection echo", () => {
  it.each(contextMenuSelection)("$name", async row => {
    const session = createStubSession();
    const setSelection = vi.fn();
    session.setSelectionIdsJsonSilent = setSelection;
    session.pickTargetsAtScreenJson = () => JSON.stringify(row.hits);
    const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => []);
    const { canvas, actions } = await mountBoard(session, { selection: row.guest, snapshot: row.snapshot, request });
    const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
    await waitFor(() => expect(board.getAttribute("data-board-snapshot-parsed")).toBe("true"));

    // The local engine reports a gesture, but the test holds the guest descriptor at its old selection.
    let rows = JSON.stringify([{ name: "select", payload: { ids: row.painted, exitHighlightIds: [] } }]);
    session.drainEventsJson = vi.fn(() => {
      const current = rows;
      rows = "[]";
      return current;
    });
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 1, 150, 150));
      window.dispatchEvent(pointer("pointermove", 1, 151, 150));
      window.dispatchEvent(pointer("pointerup", 1, 150, 150));
    });
    expect(session.calls).toContain("pointerDownScreen");
    expect(session.drainEventsJson).toHaveBeenCalled();
    expect(board.getAttribute("data-board-selection-json")).toBe(JSON.stringify(row.painted));
    expect(board.getAttribute("data-board-guest-selection-json")).toBe(JSON.stringify(row.guest));

    const actionsBefore = actions.length;
    setSelection.mockClear();
    await act(async () => { canvas.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 150, clientY: 150, button: 2 })); });
    expect(request).toHaveBeenCalledOnce();
    expect(request.mock.calls[0]?.[0].windowInstanceId).toBe("board-right");
    expect(request.mock.calls[0]?.[0].surface?.hits).toEqual((row.expectedHits ?? row.hits).map(({ domain, id, label }) => ({ domain, id, label })));
    expect(request.mock.calls[0]?.[0].surface?.selection).toEqual(row.groups);
    expect(board.getAttribute("data-board-selection-json")).toBe(JSON.stringify(row.selection));
    expect(actions.slice(actionsBefore)).toEqual(row.replacement ? [{
      action: "applyBoardEvents", window: "board-right", args: { surfaceId: "surface", eventsJson: JSON.stringify([{ name: "select", payload: { ids: row.selection, exitHighlightIds: [] } }]) },
    }] : []);
    expect(setSelection.mock.calls).toEqual(row.replacement ? [[JSON.stringify(row.selection)]] : []);
  });
});

it("requests a context menu for the painted selection during a snapshot replacement", async () => {
  const session = createStubSession();
  let deferred = false;
  session.defersDescriptorSyncFromJs = () => deferred;
  session.pickTargetsAtScreenJson = () => "[]";
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => []);
  const { canvas, resyncSnapshot } = await mountBoard(session, { selection: ["accepted"], snapshot: { nodes: [{ id: "accepted" }], edges: [] }, request });
  const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
  await waitFor(() => expect(board.getAttribute("data-board-snapshot-parsed")).toBe("true"));
  deferred = true;
  act(() => resyncSnapshot(JSON.stringify({ nodes: [{ id: "future" }], edges: [] }), '["future"]'));
  await act(async () => canvas.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 150, clientY: 150, button: 2 })));
  expect(request.mock.calls[0]?.[0].surface?.selection).toEqual([{ domain: "node", ids: ["accepted"] }]);
  expect(board.getAttribute("data-board-selection-json")).toBe('["accepted"]');
  expect(board.getAttribute("data-board-guest-selection-json")).toBe('["future"]');
});

describe("board context menu from the keyboard", () => {
  it.each(contextMenuKeyboard.keys)("$key opens menu: $opens", async row => {
    const session = createStubSession();
    const pick = vi.fn(() => '[{"domain":"node","id":"other","label":"Wrong target","generality":0}]');
    session.pickTargetsAtScreenJson = pick;
    const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [{ id: "inspect", action: "inspect", label: "Inspect selection" }]);
    const chosen = contextMenuKeyboard.selection[0]!.ids[0]!;
    const snapshot = { nodes: [{ id: chosen }, { id: "other" }], edges: [] };
    const { canvas, actions } = await mountBoard(session, { selection: [chosen], snapshot, request });
    const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
    await waitFor(() => expect(board.getAttribute("data-board-selection-json")).toBe(JSON.stringify([chosen])));
    canvas.focus();
    expect(document.activeElement).toBe(canvas);
    const commandCount = actions.length;
    const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: row.key, ...row.args });
    await act(async () => canvas.dispatchEvent(event));
    expect(event.defaultPrevented).toBe(row.opens);
    expect(request).toHaveBeenCalledTimes(Number(row.opens));
    expect(pick).not.toHaveBeenCalled();
    expect(actions).toHaveLength(commandCount);
    if (row.opens) {
      expect(canvas.getAttribute("aria-keyshortcuts")).toBe("ContextMenu Shift+F10");
      expect(canvas.getAttribute("aria-haspopup")).toBe("menu");
      expect(request.mock.calls[0]?.[0]).toMatchObject({
        windowInstanceId: "board-right",
        point: contextMenuKeyboard.point,
        menu: { id: "board2d" },
        surface: { hits: [], selection: contextMenuKeyboard.selection },
      });
      expect(document.querySelector('[role="menuitem"]')?.textContent).toContain("Inspect selection");
      const menu = document.querySelector<HTMLElement>('[role="menu"]')!;
      const menuRow = menu.querySelector<HTMLElement>('[role="menuitem"]')!;
      await waitFor(() => expect(menu.contains(document.activeElement)).toBe(true));
      await act(async () => document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true, cancelable: true })));
      expect(document.activeElement).toBe(menuRow);
      await act(async () => menuRow.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })));
      await waitFor(() => expect(document.querySelector('[role="menuitem"]')).toBeNull());
      expect(document.activeElement).toBe(canvas);
    }
  });
});

it("routes keyboard delete to its mounted board and preserves the guest arguments", async () => {
  const menu = deleteMenu[0]!;
  const selectedCommand = menu.items[0]!;
  const selected = "owned";
  const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(async () => [...menu.items, { id: "erase-all", action: "eraseAll", destructive: true }] as Awaited<ReturnType<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>>);
  const { canvas, actions } = await mountBoard(createStubSession(), { selection: [selected], snapshot: { nodes: [{ id: selected }], edges: [] }, request });
  canvas.focus();
  const key = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, key: "Delete" });
  await act(async () => canvas.dispatchEvent(key));
  expect(key.defaultPrevented).toBe(true);
  expect(request).toHaveBeenCalledOnce();
  expect(request.mock.calls[0]?.[0]).toMatchObject({
    windowInstanceId: "board-right",
    menu: { id: "board2d" },
    surface: { hits: [], selection: [{ domain: "node", ids: [selected] }] },
  });
  const commands = actions.filter(entry => entry.action === selectedCommand.action);
  expect(commands).toHaveLength(1);
  expect(commands[0]).toMatchObject({ window: "board-right", args: { ...selectedCommand.args, surfaceId: "surface" } });
  expect(actions.some(entry => entry.action === "eraseAll")).toBe(false);
  expect(document.querySelector('[role="menu"]')).toBeNull();
});

describe("board context menu response ordering", () => {
  it.each(contextMenuSelectionCustody)("$name", async row => {
    const session = createStubSession();
    session.pickTargetsAtScreenJson = () => '[{"domain":"node","id":"origin","label":"Original","generality":0}]';
    type MenuReply = Awaited<ReturnType<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>>;
    let reply!: (items: MenuReply) => void;
    const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(() => new Promise(resolve => { reply = resolve; }));
    const snapshot = { nodes: [{ id: "origin" }, { id: "other" }], edges: [] };
    const { canvas, resyncSnapshot } = await mountBoard(session, { selection: row.previous, snapshot, request });
    const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
    await waitFor(() => expect(board.getAttribute("data-board-selection-json")).toBe(JSON.stringify(row.previous)));
    await act(async () => canvas.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 150, clientY: 150, button: 2 })));
    expect(request).toHaveBeenCalledOnce();
    const resolveMenu = () => reply([{ id: "delete-selection", action: "deleteSelection", label: "Delete original" }]);
    if (row.stage === "visible") {
      await act(async () => resolveMenu());
      expect(document.querySelector('[role="menuitem"]')?.textContent).toContain("Delete original");
    }
    const showSelection = async (ids: readonly string[]) => {
      const json = JSON.stringify(ids);
      act(() => resyncSnapshot(JSON.stringify(snapshot), json));
      await waitFor(() => expect(board.getAttribute("data-board-selection-json")).toBe(json));
    };
    await showSelection(row.next);
    if (row.last) await showSelection(row.last);
    if (row.stage === "pending") await act(async () => resolveMenu());
    expect(document.querySelector('[role="menuitem"]') !== null).toBe(row.visible);
  });

  it.each(["pending", "visible"])("retires a %s menu when a different snapshot is accepted", async stage => {
    const session = createStubSession();
    session.pickTargetsAtScreenJson = () => '[{"domain":"node","id":"reused","label":"Original","generality":0}]';
    type MenuReply = Awaited<ReturnType<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>>;
    let reply!: (items: MenuReply) => void;
    const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(() => new Promise(resolve => { reply = resolve; }));
    const { canvas, resyncSnapshot } = await mountBoard(session, {
      selection: ["reused"], snapshot: { nodes: [{ id: "reused", x: 10, y: 0 }], edges: [] }, request,
    });
    const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
    await waitFor(() => expect(board.getAttribute("data-board-snapshot-parsed")).toBe("true"));
    await act(async () => canvas.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 150, clientY: 150, button: 2 })));
    expect(request).toHaveBeenCalledOnce();
    const resolveMenu = () => reply([{ id: "delete-selection", action: "deleteSelection", label: "Delete original" }]);
    if (stage === "visible") {
      await act(async () => resolveMenu());
      expect(document.querySelector('[role="menuitem"]')?.textContent).toContain("Delete original");
    }
    act(() => resyncSnapshot('{"nodes":[{"id":"reused","x":90,"y":0}],"edges":[]}', '["reused"]'));
    await waitFor(() => expect(board.getAttribute("data-board-positions-json")).toBe('{"reused":[90,0]}'));
    if (stage === "pending") await act(async () => resolveMenu());
    expect(document.querySelector('[role="menuitem"]')).toBeNull();
  });

  it.each(contextMenuResponses)("$name", async ({ clicks, replies }) => {
    const session = createStubSession();
    session.setSelectionIdsJsonSilent = vi.fn();
    session.pickTargetsAtScreenJson = (x) => {
      const id = clicks.find((click) => click.x === x)?.id;
      return JSON.stringify(id ? [{ domain: "node", id, label: id, generality: 0 }] : []);
    };
    type MenuReply = Awaited<ReturnType<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>>;
    const pending = new Map<number, (items: MenuReply) => void>();
    const request = vi.fn<NonNullable<ComponentSceneHostProps["requestContextMenu"]>>(({ point }) => new Promise<MenuReply>((resolve) => {
      if (!point) throw new Error("Board context menu request must include the click position");
      pending.set(point.x, resolve);
    }));
    const snapshot = { nodes: Array.from(new Set(clicks.map(click => click.id)), id => ({ id })), edges: [] };
    const { canvas } = await mountBoard(session, { selection: [], snapshot, request });
    const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
    await waitFor(() => expect(board.getAttribute("data-board-snapshot-parsed")).toBe("true"));

    for (const click of clicks) {
      await act(async () => canvas.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: click.x, clientY: 150, button: 2 })));
      expect(document.querySelectorAll('[role="menuitem"]')).toHaveLength(0);
      for (const reply of replies.filter((reply) => reply.afterClick === click.x)) {
        const target = clicks.find(({ x }) => x === reply.x)!;
        if (reply.dismiss === "Escape") act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
        if (reply.dismiss === "pointerdown") act(() => window.dispatchEvent(pointer("pointerdown", 1, 200, 200)));
        await act(async () => pending.get(reply.x)!([{ id: target.id, label: target.label, action: "deleteSelection" }]));
        expect(Array.from(document.querySelectorAll('[role="menuitem"]'), (item) => item.textContent)).toEqual(reply.visible.map((label) => expect.stringContaining(label)));
      }
    }
    expect(request.mock.calls.map(([value]) => value.surface?.selection)).toEqual(clicks.map(({ id }) => [{ domain: "node", ids: [id] }]));
  });
});

describe("🤏️ board 2d pinch math", () => {
  it("spreading two fingers zooms in about their centroid, within the engine's own bounds", () => {
    const camera = board2dPinchCamera(JSON.stringify({ x: 0, y: 0, zoom: 1 }), { scale: 2, panX: 0, panY: 0, rotation: 0, centroidX: 400, centroidY: 300 }, { w: 800, h: 600 })!;
    expect(camera.zoom).toBeCloseTo(2, 10);
    expect(camera.x).toBeCloseTo(0, 10);
    expect(camera.y).toBeCloseTo(0, 10);
  });

  it("clamps to the SAME zoom ceiling/floor the Rust engine's clamp_zoom applies", () => {
    expect(BOARD_2D_ZOOM_BOUNDS.min).toBe(0.05);
    expect(BOARD_2D_ZOOM_BOUNDS.max).toBe(32);
    const up = board2dPinchCamera(JSON.stringify({ x: 0, y: 0, zoom: 1 }), { scale: 1e6, panX: 0, panY: 0, rotation: 0, centroidX: 400, centroidY: 300 }, { w: 800, h: 600 })!;
    const down = board2dPinchCamera(JSON.stringify({ x: 0, y: 0, zoom: 1 }), { scale: 1e-6, panX: 0, panY: 0, rotation: 0, centroidX: 400, centroidY: 300 }, { w: 800, h: 600 })!;
    expect(up.zoom).toBe(32);
    expect(down.zoom).toBe(0.05);
  });

  it("refuses an unreadable camera instead of inventing one", () => {
    expect(board2dPinchCamera("not json", { scale: 2, panX: 0, panY: 0, rotation: 0, centroidX: 0, centroidY: 0 }, { w: 800, h: 600 })).toBeNull();
  });
});

describe("🤏️ board 2d two-finger gesture", () => {
  it("publishes one camera after the final lift and admits a fresh successor contact", async () => {
    const session = createStubSession();
    const { canvas, actions } = await mountBoard(session);
    vi.useFakeTimers();
    const row = surfacePinchFixture.gestures.spread;
    const board = surfacePinchFixture.surfaces.board2d;

    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", row.down[0].pointerId, row.down[0].x, row.down[0].y)));
    const callsBeforeTransfer = session.calls.length;
    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", row.down[1].pointerId, row.down[1].x, row.down[1].y)));
    expect(session.calls.slice(callsBeforeTransfer).filter((call) => call === "pointerUpScreen")).toHaveLength(board.transfer.syntheticPointerUps);
    expect(session.calls.slice(callsBeforeTransfer).filter((call) => call === "cancelAreaSelect")).toHaveLength(1);

    pointerBatch(() => {
      for (const event of row.move) window.dispatchEvent(pointer("pointermove", event.pointerId, event.x, event.y));
    });
    expect(actions.filter((entry) => entry.action === "setCamera")).toHaveLength(board.moves.cameraPublications);
    expect(session.camera.zoom).toBeCloseTo(row.expectedCamera.zoom, 6);
    expect(session.camera.x).toBeCloseTo(row.expectedCamera.x, 6);
    expect(session.camera.y).toBeCloseTo(row.expectedCamera.y, 6);

    const callsBeforeLifts = session.calls.length;
    pointerBatch(() => {
      window.dispatchEvent(pointer("pointerup", row.move[1].pointerId, row.move[1].x, row.move[1].y));
      window.dispatchEvent(pointer("pointerup", row.move[0].pointerId, row.move[0].x, row.move[0].y));
    });
    expect(session.calls.slice(callsBeforeLifts).filter((call) => call === "pointerUpScreen")).toHaveLength(board.lifts.pointerUps);
    await act(async () => vi.advanceTimersByTimeAsync(350));
    expect(actions.filter((entry) => entry.action === "setCamera")).toHaveLength(board.lifts.cameraPublications);
    expect(actions.filter((entry) => entry.action === "interactionSelect" || entry.action === "clearSelection")).toHaveLength(board.lifts.selectionPublications);

    const pointerDownsBeforeSuccessor = session.calls.filter((call) => call === "pointerDownScreen").length;
    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", 3, 100, 100)));
    expect(session.calls.filter((call) => call === "pointerDownScreen")).toHaveLength(pointerDownsBeforeSuccessor + 1);
  });

  it("a second contact cancels the marquee lane and the pinch drives the camera silently", async () => {
    const session = createStubSession();
    const { canvas, actions } = await mountBoard(session);

    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", 1, 300, 300)));
    expect(session.calls).toContain("pointerDownScreen");

    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", 2, 500, 300)));
    expect(session.calls).toContain("cancelAreaSelect");

    const callsAtPinchStart = session.calls.length;
    pointerBatch(() => {
      window.dispatchEvent(pointer("pointermove", 1, 200, 300));
      window.dispatchEvent(pointer("pointermove", 2, 600, 300));
    });

    expect(session.camera.zoom).toBeCloseTo(2, 6);
    expect(session.calls.slice(callsAtPinchStart)).not.toContain("pointerMoveScreen");
    expect(session.calls.slice(callsAtPinchStart)).toContain("setCameraSilent");
    expect(actions.filter((entry) => entry.action === "setCamera")).toHaveLength(0);
  });

  it("a rigid two-finger drag pans without changing zoom", async () => {
    const session = createStubSession();
    const { canvas } = await mountBoard(session);
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 1, 300, 300));
      canvas.dispatchEvent(pointer("pointerdown", 2, 500, 300));
      window.dispatchEvent(pointer("pointermove", 1, 340, 320));
      window.dispatchEvent(pointer("pointermove", 2, 540, 320));
    });
    expect(session.camera.zoom).toBeCloseTo(1, 6);
    expect(session.camera.x).toBeCloseTo(-40, 6);
    expect(session.camera.y).toBeCloseTo(-20, 6);
  });

  it("lifting one finger ends the pinch without replaying it as a click on the board", async () => {
    const session = createStubSession();
    const { canvas } = await mountBoard(session);
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 1, 300, 300));
      canvas.dispatchEvent(pointer("pointerdown", 2, 500, 300));
    });
    const callsBeforeRelease = session.calls.length;
    pointerBatch(() => window.dispatchEvent(pointer("pointerup", 2, 500, 300)));
    expect(session.calls.slice(callsBeforeRelease)).not.toContain("pointerUpScreen");
  });

  it("the finger left down after a pinch stays latched: no drag, no click, until the LAST contact lifts", async () => {
    const session = createStubSession();
    const { canvas } = await mountBoard(session);
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 1, 300, 300));
      canvas.dispatchEvent(pointer("pointerdown", 2, 500, 300));
      window.dispatchEvent(pointer("pointermove", 2, 600, 300));
    });
    const callsAfterPinch = session.calls.length;
    pointerBatch(() => {
      window.dispatchEvent(pointer("pointerup", 2, 600, 300));
      window.dispatchEvent(pointer("pointermove", 1, 250, 260));
      window.dispatchEvent(pointer("pointermove", 1, 200, 220));
      window.dispatchEvent(pointer("pointerup", 1, 200, 220));
    });
    const afterRelease = session.calls.slice(callsAfterPinch);
    expect(afterRelease).not.toContain("pointerMoveScreen");
    expect(afterRelease).not.toContain("pointerUpScreen");
    const callsAfterLatch = session.calls.length;
    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", 3, 100, 100)));
    expect(session.calls.slice(callsAfterLatch)).toContain("pointerDownScreen");
  });

  it("keeps routing a SINGLE contact through the pointer lane — a pinch path must not disable touch drag", async () => {
    const session = createStubSession();
    const { canvas } = await mountBoard(session);
    const callsBeforeGesture = session.calls.length;
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 1, 300, 300));
      window.dispatchEvent(pointer("pointermove", 1, 320, 300));
      window.dispatchEvent(pointer("pointerup", 1, 320, 300));
    });
    const gestureCalls = session.calls.slice(callsBeforeGesture);
    expect(gestureCalls).toEqual(expect.arrayContaining(["pointerDownScreen", "pointerMoveScreen", "pointerUpScreen"]));
    expect(gestureCalls).not.toContain("setCameraSilent");
  });

  it("keeps the live zoom when a pending document snapshot is applied after pinch", async () => {
    const session = createStubSession();
    const { canvas, resyncSnapshot } = await mountBoard(session);
    vi.useFakeTimers();
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 1, 300, 300));
      canvas.dispatchEvent(pointer("pointerdown", 2, 500, 300));
      window.dispatchEvent(pointer("pointermove", 2, 700, 300));
    });
    const live = { ...session.camera };
    resyncSnapshot(JSON.stringify({ nodes: [{ id: "new-node" }], edges: [] }));
    pointerBatch(() => {
      window.dispatchEvent(pointer("pointerup", 2, 700, 300));
      window.dispatchEvent(pointer("pointerup", 1, 300, 300));
    });
    await act(async () => vi.advanceTimersByTimeAsync(350));
    expect(session.camera).toEqual(live);
  });

  it("retires the owned board gesture without synthesizing an up and admits the next contact", async () => {
    const session = createStubSession();
    const { canvas } = await mountBoard(session);
    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", 7, 300, 300)));
    const callsBeforeCancel = session.calls.length;
    pointerBatch(() => window.dispatchEvent(pointer("pointercancel", 7, 320, 300)));
    expect(session.calls.slice(callsBeforeCancel)).not.toContain("pointerUpScreen");
    expect(session.calls.slice(callsBeforeCancel)).toEqual(expect.arrayContaining(["pointerCancelScreen"]));
    pointerBatch(() => canvas.dispatchEvent(pointer("pointerdown", 8, 340, 300)));
    expect(session.calls.filter((call) => call === "pointerDownScreen")).toHaveLength(2);
  });

  it("ignores another pane's pointer and keeps its own captured drag through leave", async () => {
    const session = createStubSession();
    const { canvas } = await mountBoard(session);
    pointerBatch(() => {
      window.dispatchEvent(pointer("pointermove", 9, 900, 300));
      window.dispatchEvent(pointer("pointerup", 9, 900, 300));
      window.dispatchEvent(pointer("pointercancel", 9, 900, 300));
    });
    expect(session.calls.filter((call) => call.startsWith("pointer"))).toEqual([]);
    pointerBatch(() => {
      canvas.dispatchEvent(pointer("pointerdown", 7, 300, 300));
      canvas.dispatchEvent(pointer("pointerleave", 7, 900, 300));
      window.dispatchEvent(pointer("pointermove", 7, 910, 300));
      window.dispatchEvent(pointer("pointerup", 7, 920, 300));
    });
    expect(session.calls.filter((call) => call.startsWith("pointer"))).toEqual(["pointerDownScreen", "pointerMoveScreen", "pointerUpScreen", "pointerLeaveScreen"]);
  });
});
// #endregion 🤏️PinchLaws


it("the shared outline selects the exact accepted board row and returns focus to its canvas", async () => {
  const snapshot = { nodes: outlineOwnership.nodes, edges: [] };
  const { canvas, actions } = await mountBoard(createStubSession(), { selection: outlineOwnership.initial, snapshot });
  const board = canvas.closest<HTMLElement>(".semio-board-2d-host")!;
  const selector = '[data-canvas-outline] [role="listbox"]';
  await waitFor(() => expect(board.querySelector(selector)).not.toBeNull());
  const list = board.querySelector<HTMLElement>(selector)!;
  act(() => list.focus());
  const press = (key: string) => act(() => list.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })));
  const [first, next, accept] = outlineOwnership.keys;
  press(first!);
  press(next!);
  const target = Array.from(list.querySelectorAll<HTMLElement>("[data-outline-target]")).find(option => option.dataset.outlineTarget === outlineOwnership.target)!;
  expect(list.getAttribute("aria-activedescendant")).toBe(target.id);
  press(accept!);
  await waitFor(() => expect(board.getAttribute("data-board-selection-json")).toBe(JSON.stringify(outlineOwnership.expected)));
  expect(document.activeElement).toBe(canvas);
  const selected = actions.find(action => action.action === "applyBoardEvents"
    && typeof action.args?.eventsJson === "string"
    && JSON.parse(action.args.eventsJson).some((event: { name: string; payload?: { ids?: readonly string[] } }) =>
      event.name === "select" && event.payload?.ids?.includes(outlineOwnership.target)));
  expect(selected).toMatchObject({ action: "applyBoardEvents", window: outlineOwnership.window, args: { surfaceId: "surface" } });
});
