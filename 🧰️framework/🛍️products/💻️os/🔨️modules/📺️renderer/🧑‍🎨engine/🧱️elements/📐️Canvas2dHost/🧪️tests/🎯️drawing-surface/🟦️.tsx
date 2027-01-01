/** 🎯️ The 2D drawing surface is a named tab stop a press focuses, and the shell reads its window from it, so Tab can cycle there and Shift+Tab leave it. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import Ajv from "ajv";
import { DatabaseSync } from "node:sqlite";
import fixture from "../🧫️fixtures/🎯️keyboard-cursor/blur-cancel.json" with { type: "json" };
import schema from "../🧫️fixtures/🎯️keyboard-cursor/blur-cancel.schema.json" with { type: "json" };
import { afterEach, expect, it, vi } from "vitest";
import { Canvas2dHost } from "../../🟦️.tsx";
import { drawingSurfaceWindowV1 } from "../../../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";

const state = vi.hoisted(() => ({ onContextLost: undefined as ((physical: boolean) => void) | undefined, onPointerStart: undefined as (() => void) | undefined, onPhysicalContactChange: undefined as ((held: boolean) => void) | undefined, sessionRef: { current: null as any }, textPressRef: { current: () => {} }, scene: { layersJson: "[]" }, cameraRef: { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} } }));
vi.mock("../../🔶️scene/🟦️.tsx", () => ({ useSceneState: () => ({ readLayers: () => [], deactivateSession: () => {}, gestureOwner: {}, windowInstanceId: "plan", containerRef: { current: null }, cameraRef: state.cameraRef, sessionRef: state.sessionRef, textPressRef: state.textPressRef, scene: state.scene, viewportSize: { width: 1, height: 1 } }) }));
vi.mock("../../🔸️publish-catalogue-drag/🟦️.tsx", () => ({ usePublishCatalogueDragState: () => ({}) }));
vi.mock("../../🟠️context-menu/🟦️.tsx", () => ({ useContextMenu: () => ({ onContextMenuKey: () => {} }) }));
vi.mock("../../🧭️gumball/🟦️.tsx", () => ({ Canvas2dGumballOverlay: () => null }));
vi.mock("../../../👕️canvas-presence/🟦️.tsx", () => ({ CanvasPresenceOverlayV1: () => null }));
vi.mock("@semio-tech/framework/canvas/react-renderer", () => ({ WasmCanvas: ({ onContextLost, onPointerStart, onPhysicalContactChange }: { onContextLost?: (physical: boolean) => void; onPointerStart?: () => void; onPhysicalContactChange?: (held: boolean) => void }) => { state.onContextLost = onContextLost; state.onPointerStart = onPointerStart; state.onPhysicalContactChange = onPhysicalContactChange; return null; } }));
afterEach(() => { cleanup(); state.sessionRef.current = null; state.scene.layersJson = "[]"; state.onContextLost = undefined; state.onPointerStart = undefined; state.onPhysicalContactChange = undefined; });

it("is a named tab stop that a press focuses", () => {
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
  const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!;
  expect([surface.getAttribute("role"), surface.tabIndex, Boolean(surface.getAttribute("aria-label"))]).toEqual(["group", 0, true]);
  fireEvent.pointerDown(surface);
  expect(document.activeElement).toBe(surface);
  expect(drawingSurfaceWindowV1(document.activeElement)).toBe("plan");
});

it("clears the held keyboard cursor when focus leaves and the session cancels", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const session = { pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), moveCamera: vi.fn(), commitNudge: vi.fn(), cancelGesture: vi.fn(() => true) };
  state.sessionRef.current = session; state.scene.layersJson = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft", escape: "app" } }]);
  const outside = document.createElement("button"); document.body.append(outside);
  try {
    const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
    const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!, cursor = () => container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!;
    act(() => surface.focus()); fireEvent.keyDown(surface, { key: fixture.keys[0] }); fireEvent.keyDown(surface, { key: fixture.keys[1] });
    expect(cursor().dataset.canvasKeyboardCursor).toBe(fixture.states[0]);
    act(() => outside.focus()); expect(session.cancelGesture).toHaveBeenCalledTimes(1); expect(cursor().dataset.canvasKeyboardCursor).toBe(fixture.states[1]);
    act(() => surface.focus()); fireEvent.keyDown(surface, { key: fixture.keys[2] }); expect(cursor().dataset.canvasKeyboardCursor).toBe(fixture.states[2]);
    using sqlite = new DatabaseSync(":memory:"); const expected = sqlite.prepare("select ? as count").get(fixture.presses) as { count: number };
    expect(session.pointerDown).toHaveBeenCalledTimes(expected.count); expect(session.pointerUp).not.toHaveBeenCalled();
  } finally { outside.remove(); }
});

it("keeps a held keyboard gesture when focus moves within the surface", () => {
  const session = { pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), moveCamera: vi.fn(), commitNudge: vi.fn(), cancelGesture: vi.fn(() => true) };
  state.sessionRef.current = session; state.scene.layersJson = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]);
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
  const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!, inside = document.createElement("button"); surface.append(inside);
  act(() => surface.focus()); fireEvent.keyDown(surface, { key: fixture.keys[0] }); fireEvent.keyDown(surface, { key: fixture.keys[1] });
  act(() => inside.focus()); expect(session.cancelGesture).not.toHaveBeenCalled();
  expect(container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("down");
});

it("forwards canvas context loss to its keyboard owner", () => {
  const session = { pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn(), moveCamera: vi.fn() };
  state.sessionRef.current = session; state.scene.layersJson = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]);
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
  const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!; fireEvent.keyDown(surface, { key: "ArrowRight" }); fireEvent.keyDown(surface, { key: "Enter" });
  expect(state.onContextLost).toBeTypeOf("function"); act(() => state.onContextLost!(false));
  expect(session.pointerInterrupted).toHaveBeenCalledTimes(1); expect(container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("up");
});

it("forwards a physical pointer start to its keyboard owner", () => {
  const session = { pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn(), moveCamera: vi.fn() };
  state.sessionRef.current = session; state.scene.layersJson = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]);
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
  const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!; fireEvent.keyDown(surface, { key: "ArrowRight" }); fireEvent.keyDown(surface, { key: "Enter" });
  expect(state.onPointerStart).toBeTypeOf("function"); act(() => state.onPointerStart!());
  expect(session.pointerInterrupted).toHaveBeenCalledTimes(1); expect(container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]")!.dataset.canvasKeyboardCursor).toBe("up");
});

it("gates keyboard gestures while its canvas owns physical contact", () => {
  const session = { pointerDown: vi.fn(), pointerMove: vi.fn(), pointerUp: vi.fn(), pointerInterrupted: vi.fn(), moveCamera: vi.fn(), nudgeKeyDown: vi.fn(() => false) };
  state.sessionRef.current = session; state.scene.layersJson = JSON.stringify([{ role: "meta", utility: "pencil", keyboardCursor: { mode: "drag", finish: "canvasCommitDraft" } }]);
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!;
  expect(state.onPhysicalContactChange).toBeTypeOf("function"); act(() => state.onPhysicalContactChange!(true));fireEvent.keyDown(surface, { key: "ArrowRight" });fireEvent.keyDown(surface, { key: "Enter" });
  expect(session.pointerDown).not.toHaveBeenCalled();expect(session.pointerMove).not.toHaveBeenCalled();
  expect(fireEvent.keyDown(surface, { key: "Escape" })).toBe(true);expect(fireEvent.keyDown(surface, { key: "Tab" })).toBe(true);expect(fireEvent.keyDown(surface, { key: "ArrowRight", ctrlKey: true })).toBe(true);
  act(() => state.onPhysicalContactChange!(false));fireEvent.keyDown(surface, { key: "ArrowRight" });fireEvent.keyDown(surface, { key: "Enter" });expect(session.pointerDown).toHaveBeenCalledTimes(1);
});
