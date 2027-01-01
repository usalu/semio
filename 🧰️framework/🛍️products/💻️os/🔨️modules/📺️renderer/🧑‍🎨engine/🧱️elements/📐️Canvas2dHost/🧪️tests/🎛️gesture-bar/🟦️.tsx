/** 🎛️ The 2D host shows the gesture bar from what the scene publishes on its meta layer. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { Canvas2dHost } from "../../🟦️.tsx";
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";

const scene = { layersJson: "[]" };
const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
vi.mock("../../🔶️scene/🟦️.tsx", () => ({ useSceneState: () => ({ readLayers: () => [], deactivateSession: () => {}, gestureOwner: {}, windowInstanceId: "plan", containerRef: { current: null }, cameraRef: camera, sessionRef: { current: null }, textPressRef: { current: () => {} }, viewportSize: { width: 1, height: 1 }, scene }) }));
vi.mock("../../🔸️publish-catalogue-drag/🟦️.tsx", () => ({ usePublishCatalogueDragState: () => ({}) }));
vi.mock("../../🟠️context-menu/🟦️.tsx", () => ({ useContextMenu: () => ({}) }));
vi.mock("../../🧭️gumball/🟦️.tsx", () => ({ Canvas2dGumballOverlay: () => null }));
vi.mock("../../../👕️canvas-presence/🟦️.tsx", () => ({ CanvasPresenceOverlayV1: () => null }));
vi.mock("@semio-tech/framework/canvas/react-renderer", () => ({ WasmCanvas: () => null }));
afterEach(cleanup);

const picked = { id: "a", type: "rect", selected: true };

it.each([[{ gesture: true }, [], true], [{ gestureCycle: true }, [], true], [{}, [], false], [{}, [picked], true], [{ utility: "wall" }, [picked], false]])("a meta layer of %j over %j shows the bar after a touch: %s", (meta, layers, shown) => {
  scene.layersJson = JSON.stringify([{ role: "meta", ...meta }, ...layers]);
  const { container } = render(<Canvas2dHost node={{ surfaceId: "plan", controllerId: "editor" } as never} onAction={() => {}} />);
  const event = new MouseEvent("pointerdown", { bubbles: true });
  Object.defineProperty(event, "pointerType", { value: "touch" });
  act(() => void window.dispatchEvent(event));
  expect(container.querySelector("[data-gesture-bar]")).toBeNull();
  act(() => void container.querySelector("[data-drawing-surface]")!.dispatchEvent(event));
  expect(container.querySelector("[data-gesture-bar]") !== null).toBe(shown);
});
