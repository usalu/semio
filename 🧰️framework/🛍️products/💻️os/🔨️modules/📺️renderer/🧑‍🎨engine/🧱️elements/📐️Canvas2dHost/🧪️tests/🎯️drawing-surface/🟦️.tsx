/** 🎯️ The 2D drawing surface is a named tab stop a press focuses, and the shell reads its window from it, so Tab can cycle there and Shift+Tab leave it. */
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { Canvas2dHost } from "../../🟦️.tsx";
import { drawingSurfaceWindowV1 } from "../../../🏛️ShellHost/⌨️gesture-keys/🟦️.ts";

vi.mock("../../🔶️scene/🟦️.tsx", () => ({ useSceneState: () => ({ gestureOwner: {}, windowInstanceId: "plan", containerRef: { current: null }, cameraRef: { current: { x: 0, y: 0, zoom: 1 } }, sessionRef: { current: null }, scene: { layersJson: "[]" }, viewportSize: { width: 1, height: 1 } }) }));
vi.mock("../../🔸️publish-catalogue-drag/🟦️.tsx", () => ({ usePublishCatalogueDragState: () => ({}) }));
vi.mock("../../🟠️context-menu/🟦️.tsx", () => ({ useContextMenu: () => ({}) }));
vi.mock("../../🧭️gumball/🟦️.tsx", () => ({ Canvas2dGumballOverlay: () => null }));
vi.mock("../../../👕️canvas-presence/🟦️.tsx", () => ({ CanvasPresenceOverlayV1: () => null }));
vi.mock("@semio-tech/framework/canvas/react-renderer", () => ({ WasmCanvas: () => null }));
afterEach(cleanup);

it("is a named tab stop that a press focuses", () => {
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
  const surface = container.querySelector<HTMLElement>("[data-drawing-surface]")!;
  expect([surface.getAttribute("role"), surface.tabIndex, Boolean(surface.getAttribute("aria-label"))]).toEqual(["group", 0, true]);
  fireEvent.pointerDown(surface);
  expect(document.activeElement).toBe(surface);
  expect(drawingSurfaceWindowV1(document.activeElement)).toBe("plan");
});
