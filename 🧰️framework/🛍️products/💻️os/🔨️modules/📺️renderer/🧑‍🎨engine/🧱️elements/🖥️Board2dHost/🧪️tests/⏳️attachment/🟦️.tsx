import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { Component, createElement, type ReactNode } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { UiComponentSceneNode } from "@semio-tech/framework";
import type { Board2dWasmSession } from "@semio-tech/framework/canvas/react-renderer";
import { Board2dHost } from "../../🟦️.tsx";
import { BoardSessionFactoryContext, createBoardPeerScope } from "../../../🪪️WasmSessionLoader/🟦️.tsx";
import corpus from "./🧫️fixtures/🔣️.json";
import { resolveIntroductionPoint, windowElementId } from "@semio-tech/ui-react";
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1 } from "../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import { clearArtifactPresenceRosterV1, clearLocalPresenceActorV1, publishArtifactPresenceRosterV1, publishLocalPresenceActorV1 } from "../../../👕️canvas-presence/🟦️.ts";
import cameraFixture from "./🧫️fixtures/board-overlay-camera.json";

beforeEach(() => { vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null); });
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

class AttachmentBoundary extends Component<{ children: ReactNode; errors: string[] }, { error: Error | null }> {
  state = { error: null as Error | null };
  static getDerivedStateFromError(error: Error) { return { error }; }
  componentDidCatch(error: Error) { this.props.errors.push(error.message); }
  render() { return this.state.error ? createElement("div", { role: "alert" }, this.state.error.message) : this.props.children; }
}

it.each(corpus.cases)("keeps the WASM session exclusively borrowed: $name", async row => {
  const calls: string[] = [], violations: string[] = [], errors: string[] = [], selectionOptions: unknown[][] = [];
  let complete!: () => void, rejectAttachment!: (error: Error) => void, borrowed = false, resized: (() => void) | undefined;
  const attachment = new Promise<void>((resolve, reject) => { complete = resolve; rejectAttachment = reject; });
  const session = new Proxy({
    attach_canvas: async () => { borrowed = true; calls.push("attach-start"); try { await attachment; calls.push("attach-complete"); } catch (error) { calls.push("attach-error"); throw error; } finally { borrowed = false; } },
    free: () => { if (borrowed) { violations.push("free"); throw Error("borrowed: free"); } calls.push("free"); if (row.freeFailure) throw Error("free refused"); },
    setSelectionOptions: (...args: unknown[]) => { selectionOptions.push(args); },
    renderFrame: () => { if (row.renderFailure) throw Error("render refused"); },
  }, { get(target, key) {
    if (key in target) return Reflect.get(target, key);
    if (key === "then" || typeof key !== "string") return undefined;
    return () => { if (borrowed) { violations.push(key); throw Error("borrowed: " + key); } return key === "loadBoardSnapshotJson" ? true : key === "drainEventsJson" ? "[]" : key.endsWith("Json") ? "{}" : undefined; };
  } }) as unknown as Board2dWasmSession;
  vi.stubGlobal("ResizeObserver", class { constructor(callback: () => void) { resized = callback; } observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, width: 800, height: 600, top: 0, left: 0, right: 800, bottom: 600, toJSON: () => ({}) });
  const factory = { pluginId: "test", appId: "test", instanceId: 1, create: async () => session, scope: createBoardPeerScope() };
  const scene = (x: number) => ({ type: "componentScene", controllerId: "controller", surfaceId: "surface", componentKind: "board-2d", board2d: { snapshotJson: JSON.stringify({ nodes: [], edges: [], camera: { x, y: 0, zoom: 1 } }), cameraJson: JSON.stringify({ x, y: 0, zoom: 1 }), glyphCatalogsJson: "{}", selectionJson: "[]", interactive: true, selectionMethod: row.selection.method, selectableNodes: row.selection.nodes, selectableEdges: row.selection.edges, selectableHandles: row.selection.handles, gridSnapEnabled: false, gridFactor: 1, suggestionOffset: 0, brushWeightsJson: "{}", placementCompatibilityJson: "{}", lodMode: "automatic" } }) as UiComponentSceneNode;
  const board = (x: number) => createElement(AttachmentBoundary, { errors, children: createElement(BoardSessionFactoryContext.Provider, { value: factory }, createElement(Board2dHost, { node: scene(x), onAction: () => {} })) });
  const view = render(board(0));
  await act(async () => { await Promise.resolve(); });
  expect(calls).toEqual(["attach-start"]);
  if (row.update) { view.rerender(board(10)); act(() => resized?.()); }
  if (row.closeBefore) { view.unmount(); expect(calls).toEqual(["attach-start"]); }
  await act(async () => { if (row.settle === "reject") rejectAttachment(Error("attach refused")); else complete(); await attachment.catch(() => {}); });
  if (row.refreshAfter) await act(async () => { view.rerender(board(10)); await Promise.resolve(); });
  if (!row.closeBefore && row.settle === "resolve" && !row.renderFailure) { expect(view.container.querySelector(".semio-board-2d-host")?.getAttribute("data-board-snapshot-parsed")).toBe("true"); view.unmount(); }
  expect(errors).toEqual(row.errors);
  expect(selectionOptions).toEqual(row.expectedSelectionOptions);
  expect(violations).toEqual([]);
  expect(calls).toEqual(row.expected);
});

it("clears annotations when the board session or scene is replaced", async () => {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, width: 800, height: 600, top: 0, left: 0, right: 800, bottom: 600, toJSON: () => ({}) });
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  let accepted = true;
  const session = new Proxy({ attach_canvas: async () => {}, renderFrame: () => {}, free: () => {}, loadBoardSnapshotJson: (json: string) => { if (json === "trapped") throw new WebAssembly.RuntimeError("unreachable"); return accepted; }, annotationPaintStateJson: () => JSON.stringify({ edges: [{ id: "e", text: "Old label", x: 40, y: 40 }] }) }, { get(target, key) {
    if (key in target) return Reflect.get(target, key);
    if (key === "then" || typeof key !== "string") return undefined;
    return () => key === "loadBoardSnapshotJson" ? true : key === "drainEventsJson" ? "[]" : key.endsWith("Json") ? "{}" : undefined;
  } }) as unknown as Board2dWasmSession;
  const scope = createBoardPeerScope();
  const first = { pluginId: "test", appId: "test", instanceId: 1, create: vi.fn(async () => session), scope };
  const second = { ...first, create: () => new Promise<Board2dWasmSession>(() => {}) };
  const node = { type: "componentScene", controllerId: "controller", surfaceId: "surface", componentKind: "board-2d", board2d: { snapshotJson: "{}", cameraJson: "{}", glyphCatalogsJson: "{}", selectionJson: "[]", interactive: false, selectionMethod: "rectangle", gridFactor: 1, suggestionOffset: 0, brushWeightsJson: "{}", placementCompatibilityJson: "{}", lodMode: "automatic" } } as UiComponentSceneNode;
  const board = (factory: typeof first, current: UiComponentSceneNode) => createElement(BoardSessionFactoryContext.Provider, { value: factory }, createElement(Board2dHost, { node: current, onAction: () => {} }));
  const view = render(board(first, node));
  await act(async () => { await Promise.resolve(); await Promise.resolve(); });
  expect(view.container.textContent).toContain("Old label");
  accepted = false;
  await act(async () => { view.rerender(board(first, { ...node, board2d: { ...node.board2d!, snapshotJson: "invalid" } })); });
  expect(view.container.textContent).toContain("Old label");
  expect(view.container.querySelector('[role="alert"]')).not.toBeNull();
  accepted = true;
  await act(async () => { view.rerender(board(first, node)); });
  expect(view.container.querySelector('[role="alert"]')).toBeNull();
  await act(async () => { view.rerender(board(first, { ...node, board2d: { ...node.board2d!, snapshotJson: "trapped" } })); });
  expect(view.container.querySelector(".semio-board-2d-host")?.getAttribute("data-board-snapshot-parsed")).toBe("false");
  expect(view.container.querySelector('[role="alert"]')).not.toBeNull();
  expect(view.container.textContent).toContain("Old label");
  await act(async () => { view.rerender(board(first, node)); });
  expect(view.container.querySelector('[role="alert"]')).toBeNull();
  await act(async () => { view.rerender(board(second, node)); await Promise.resolve(); });
  expect(view.container.textContent).not.toContain("Old label");
  await act(async () => { view.rerender(board(first, node)); await Promise.resolve(); await Promise.resolve(); });
  expect(view.container.textContent).toContain("Old label");
  await act(async () => { view.rerender(board(first, { ...node, board2d: undefined })); });
  expect(view.container.querySelector(".semio-board-2d-annotations")).toBeNull();
  await act(async () => { view.rerender(board(first, node)); await Promise.resolve(); await Promise.resolve(); });
  expect(first.create).toHaveBeenCalledTimes(3);
  expect(view.container.textContent).toContain("Old label");
  await act(async () => { view.rerender(board(second, node)); await Promise.resolve(); });
  expect(view.container.textContent).not.toContain("Old label");
});

it("paints pending before applying and coalesces large snapshots", async () => {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, width: 800, height: 600, top: 0, left: 0, right: 800, bottom: 600, toJSON: () => ({}) });
  let resize = () => {};
  vi.stubGlobal("ResizeObserver", class {
    constructor(private readonly callback: () => void) {}
    observe(target: Element) { if (target.classList.contains("semio-board-2d-host")) resize = this.callback; }
    unobserve() {}
    disconnect() {}
  });
  const frames = new Map<number, FrameRequestCallback>(); let frameId = 0;
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { frames.set(++frameId, callback); return frameId; });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => frames.delete(id));
  const tick = () => { const batch = [...frames.values()]; frames.clear(); batch.forEach(callback => callback(0)); };
  const loaded: string[] = []; let deferred = false;
  let cameraX = 0;
  const setCameraSilent = vi.fn((x: number) => { cameraX = x; });
  const setSelectionIdsJsonSilent = vi.fn();
  const setHoveredIdSilent = vi.fn();
  const setHighlightedIdsJson = vi.fn();
  const setKindCatalogsJson = vi.fn();
  const setHandleLinkCompatJson = vi.fn();
  const glyphs = (id: string) => JSON.stringify({ nodeKinds: [{ id }] });
  const compatibility = (id: string) => JSON.stringify([{ source: id, target: id }]);
  const session = new Proxy({ cameraJson: () => JSON.stringify({ x: cameraX, y: 0, zoom: 1 }), setCameraSilent, setSelectionIdsJsonSilent, setHoveredIdSilent, setHighlightedIdsJson, setKindCatalogsJson, setHandleLinkCompatJson, defersDescriptorSyncFromJs: () => deferred, attach_canvas: async () => {}, renderFrame: () => {}, free: () => {}, loadBoardSnapshotJson: (json: string) => { loaded.push(json); return true; } }, { get(target, key) { if (key in target) return Reflect.get(target, key); if (key === "then" || typeof key !== "string") return undefined; return () => key === "drainEventsJson" ? "[]" : key.endsWith("Json") ? "{}" : undefined; } }) as unknown as Board2dWasmSession;
  const factory = { pluginId: "test", appId: "test", instanceId: 1, create: async () => session, scope: createBoardPeerScope() };
  const node = { type: "componentScene", controllerId: "controller", surfaceId: "surface", componentKind: "board-2d", board2d: { snapshotJson: "{}", cameraJson: "{}", glyphCatalogsJson: "{}", selectionJson: "[]", interactive: false, selectionMethod: "rectangle", gridFactor: 1, suggestionOffset: 0, brushWeightsJson: "{}", placementCompatibilityJson: "{}", lodMode: "automatic" } } as UiComponentSceneNode;
  const runtimeKey = "board-overlay-camera";
  const owners = new LocalDocumentOwnerRegistryV1();
  const owner = owners.acquire({ pluginId: "test", appId: "test", sessionInstanceId: 1, runtimeKey, clientInstanceId: runtimeKey });
  const [worldX, worldY] = cameraFixture.world;
  publishLocalPresenceActorV1(runtimeKey, "self");
  publishArtifactPresenceRosterV1(runtimeKey, [{ actor: "peer", label: "Peer", color: 2, connectedAtMs: 1, views: [{ windowId: "surface", space: "canvas", kind: { kind: "canvas", x: 0, y: 0, zoom: 1 }, size: [800, 600], pointer: [worldX!, worldY!, 0] }] }]);
  const board = (json: string, x = 0, selection: string[] = []) => createElement(LocalDocumentOwnerContext.Provider, { value: owner }, createElement(WindowInstanceIdContext.Provider, { value: "surface" }, createElement(BoardSessionFactoryContext.Provider, { value: factory }, createElement(Board2dHost, { node: { ...node, board2d: { ...node.board2d!, snapshotJson: json, cameraJson: JSON.stringify({ x, y: 0, zoom: 1 }), selectionJson: JSON.stringify(selection), hoveredId: selection[0], highlightedIdsJson: JSON.stringify(selection), glyphCatalogsJson: glyphs(selection[0] ?? "initial"), placementCompatibilityJson: compatibility(selection[0] ?? "initial") } }, onAction: () => {} }))));
  const view = render(board("{}"));
  await act(async () => { await Promise.resolve(); await Promise.resolve(); });
  expect(loaded).toEqual(["{}"]);
  const host = view.container.querySelector(".semio-board-2d-host")!;
  const cursorX = () => (host.querySelector("[data-peer-cursor]") as HTMLElement | null)?.style.left;
  const introPoint = () => resolveIntroductionPoint({kind: "canvas", id: windowElementId("surface"), x: worldX!, y: worldY!});
  expect(cursorX()).toBe(cameraFixture.screenX.initial + "px");
  const status = host.querySelector('[role="status"]');
  expect(status?.textContent).toBe("");
  expect(host.hasAttribute("aria-busy")).toBe(false);
  const large = JSON.stringify({ nodes: [{ id: "superseded" }], label: "界".repeat(100000) });
  const latest = JSON.stringify({ nodes: [{ id: "__proto__", x: 2, y: 1 }, { id: "current", x: 7, y: 3 }], edges: [{ id: "a" }, { id: "b" }], label: "y".repeat(300000) });
  await act(async () => { view.rerender(board(large, 100, ["superseded"])); });
  expect(cursorX()).toBe(cameraFixture.screenX.initial + "px");
  expect(introPoint()).toMatchObject({ x: cameraFixture.screenX.initial });
  expect(setCameraSilent).toHaveBeenLastCalledWith(0, 0, 1);
  expect(setSelectionIdsJsonSilent).toHaveBeenLastCalledWith("[]");
  expect(setHoveredIdSilent).toHaveBeenLastCalledWith(null);
  expect(setHighlightedIdsJson).toHaveBeenLastCalledWith("[]");
  expect(setKindCatalogsJson).toHaveBeenLastCalledWith(glyphs("initial"));
  expect(setHandleLinkCompatJson).toHaveBeenLastCalledWith(compatibility("initial"));
  expect(loaded).toHaveLength(1);
  expect(host.querySelector("canvas")?.getAttribute("aria-busy")).toBe("true");
  expect(host.querySelector('[role="status"]')).toBe(status);
  expect(status?.textContent).toBeTruthy();
  expect(host.getAttribute("data-board-nodes")).toBe("0");
  await act(async () => { cameraX = 5; resize(); tick(); view.rerender(board(latest, 7, ["current"])); });
  expect(cursorX()).toBe(cameraFixture.screenX.localPan + "px");
  expect(introPoint()).toMatchObject({ x: cameraFixture.screenX.localPan });
  await act(async () => { tick(); });
  expect(loaded).toEqual(["{}"]);
  await act(async () => { tick(); });
  expect(loaded).toEqual(["{}", latest]);
  expect(setCameraSilent).toHaveBeenLastCalledWith(7, 0, 1);
  expect(setSelectionIdsJsonSilent).toHaveBeenLastCalledWith('["current"]');
  expect(setHoveredIdSilent).toHaveBeenLastCalledWith("current");
  expect(setHighlightedIdsJson).toHaveBeenLastCalledWith('["current"]');
  expect(setHoveredIdSilent).not.toHaveBeenCalledWith("superseded");
  expect(setKindCatalogsJson.mock.calls).toEqual([[glyphs("initial")], [glyphs("current")]]);
  expect(setHandleLinkCompatJson.mock.calls).toEqual([[compatibility("initial")], [compatibility("current")]]);
  expect(host.getAttribute("data-board-nodes")).toBe("2");
  expect(host.getAttribute("data-board-edges")).toBe("2");
  expect(JSON.parse(host.getAttribute("data-board-positions-json")!)).toEqual({ ["__proto__"]: [2, 1], current: [7, 3] });
  expect(host.querySelector("canvas")?.getAttribute("aria-busy")).toBe("false");
  expect(host.querySelector('[role="status"]')).toBe(status);
  expect(status?.textContent).toBe("");
  await act(async () => { tick(); });
  expect(cursorX()).toBe(cameraFixture.screenX.accepted + "px");
  expect(introPoint()).toMatchObject({ x: cameraFixture.screenX.accepted });
  deferred = true;
  await act(async () => { view.rerender(board(large)); });
  await act(async () => { tick(); tick(); });
  expect(loaded).toEqual(["{}", latest]);
  deferred = false;
  await act(async () => { factory.scope.peers.get("controller")?.get("surface")?.onPeerGestureEnded(null); });
  await act(async () => { tick(); });
  expect(loaded).toEqual(["{}", latest]);
  await act(async () => { tick(); });
  expect(loaded).toEqual(["{}", latest, large]);
  await act(async () => { view.rerender(board(latest)); });
  let settlePeer!: () => void;
  const peerSettlement = new Promise<void>(resolve => { settlePeer = resolve; });
  await act(async () => { factory.scope.peers.get("controller")?.get("surface")?.onPeerGestureEnded(peerSettlement); tick(); tick(); });
  expect(loaded).toEqual(["{}", latest, large]);
  expect(host.getAttribute("data-board-nodes")).toBe("1");
  expect(host.querySelector("canvas")?.getAttribute("aria-busy")).toBe("true");
  await act(async () => { settlePeer(); await peerSettlement; });
  await act(async () => { tick(); });
  await act(async () => { tick(); });
  expect(loaded).toEqual(["{}", latest, large, latest]);
  expect(host.getAttribute("data-board-nodes")).toBe("2");
  expect(host.querySelector("canvas")?.getAttribute("aria-busy")).toBe("false");
  await act(async () => { view.rerender(board(large)); });
  let settleAfterUnmount!: () => void;
  const retiringSettlement = new Promise<void>(resolve => { settleAfterUnmount = resolve; });
  await act(async () => { factory.scope.peers.get("controller")?.get("surface")?.onPeerGestureEnded(retiringSettlement); });
  view.unmount();
  await act(async () => { settleAfterUnmount(); await retiringSettlement; });
  owners.retireAll();
  clearLocalPresenceActorV1(runtimeKey);
  clearArtifactPresenceRosterV1(runtimeKey);
  act(() => { tick(); tick(); });
  expect(loaded).toEqual(["{}", latest, large, latest]);
});

