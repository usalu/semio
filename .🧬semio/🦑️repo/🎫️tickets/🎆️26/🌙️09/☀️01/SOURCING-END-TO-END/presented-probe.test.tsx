import { render, cleanup } from "@testing-library/react";
import { createElement } from "react";
import { Scene, PerspectiveCamera } from "three";
import { expect, it, vi } from "vitest";
const root = vi.hoisted(() => ({ scene: null as unknown, invalidate: () => {} }));
vi.mock("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🟦️.tsx", () => ({ useThree: (select: (state: typeof root) => unknown) => select(root), useFrame: () => {} }));
import { World3dPaintedProbe } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🪞️shown/🟦️.ts";
it("records screen scene completion, ignores offscreen targets and restores the callback", () => {
  const scene = new Scene(), earlier = vi.fn(), onPresented = vi.fn(), camera = new PerspectiveCamera();
  scene.onAfterRender = earlier; root.scene = scene;
  const view = render(createElement(World3dPaintedProbe, { of: {}, onPainted: () => {}, onPresented }));
  const renderTarget = { getRenderTarget: () => ({}) }, screen = { getRenderTarget: () => null };
  scene.onAfterRender(renderTarget as never, scene, camera, undefined as never, undefined as never, undefined as never);
  expect(onPresented).not.toHaveBeenCalled();
  scene.onAfterRender(screen as never, scene, camera, undefined as never, undefined as never, undefined as never);
  expect(onPresented).toHaveBeenCalledExactlyOnceWith(camera); expect(earlier).toHaveBeenCalledTimes(2);
  view.unmount(); expect(scene.onAfterRender).toBe(earlier); cleanup();
});

it("does not report after unmount when another scene wrapper remains", () => {
  const scene = new Scene(), onPresented = vi.fn(), camera = new PerspectiveCamera(); root.scene = scene;
  const view = render(createElement(World3dPaintedProbe, { of: {}, onPainted: () => {}, onPresented }));
  const earlier = scene.onAfterRender;
  scene.onAfterRender = function (...args) { earlier.apply(this, args); };
  view.unmount();
  scene.onAfterRender({ getRenderTarget: () => null } as never, scene, camera, undefined as never, undefined as never, undefined as never);
  expect(onPresented).not.toHaveBeenCalled(); cleanup();
});
