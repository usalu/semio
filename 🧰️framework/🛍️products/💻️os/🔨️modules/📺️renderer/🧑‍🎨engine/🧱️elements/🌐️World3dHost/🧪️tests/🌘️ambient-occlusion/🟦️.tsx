/** 🌘️ Ambient occlusion laws over `🧫️fixtures/🌘️ambient-occlusion.json`: stillness, pass wiring on the screen frame only, disposal and no frame while idle. */
import { cleanup, render } from "@testing-library/react";
import { createElement } from "react";
import { Box3, Camera, CustomBlending, type Mesh, OneFactor, PerspectiveCamera, Scene, type ShaderMaterial, SrcColorFactor, Vector2, Vector3, type WebGLRenderTarget, ZeroFactor } from "three";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../../🧫️fixtures/🌘️ambient-occlusion.json" with { type: "json" };
import { createWorld3dAmbientOcclusionPassV1, createWorld3dStillnessV1, world3dAmbientOcclusionRadiusV1 } from "../../🌘️ambient-occlusion/🟦️.ts";
import { World3dAmbientOcclusion } from "../../🌘️ambient-occlusion/🎬️scene/🟦️.tsx";

const root = vi.hoisted(() => ({ state: null as unknown as { scene: unknown; invalidate: () => void; gl: ReturnType<typeof fakeRenderer>["gl"] } }));
vi.mock("@react-three/fiber", async (importOriginal) => ({ ...((await importOriginal()) as Record<string, unknown>), useThree: (selector: (state: typeof root.state) => unknown) => selector(root.state) }));

type Draw = { readonly scene: Scene; readonly target: WebGLRenderTarget | null; readonly autoClear: boolean; readonly shadowAuto: boolean };

function fakeRenderer(size = { width: 800, height: 600 }) {
  const draws: Draw[] = [];
  let target: WebGLRenderTarget | null = null;
  const gl = {
    autoClear: true,
    domElement: document.createElement("canvas"),
    getContext: () => ({ isContextLost: () => false }),
    shadowMap: { autoUpdate: true, needsUpdate: true },
    getDrawingBufferSize: (into: Vector2) => into.set(size.width, size.height),
    getRenderTarget: () => target,
    setRenderTarget: (next: WebGLRenderTarget | null) => void (target = next),
    render(scene: Scene, camera: Camera) {
      draws.push({ scene, target, autoClear: gl.autoClear, shadowAuto: gl.shadowMap.autoUpdate });
      scene.onAfterRender(gl as never, scene, camera, undefined as never, undefined as never, undefined as never);
    },
  };
  return { gl, draws, size };
}

const materialOf = (draw: Draw) => (draw.scene.children[0] as Mesh).material as ShaderMaterial;

describe("🌘️ world 3d ambient occlusion", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("sizes the sampling radius from the scene, checked against three's box", () => {
    for (const { bounds, radius } of fixture.radius) {
      expect(world3dAmbientOcclusionRadiusV1(bounds as never)).toBeCloseTo(radius, 12);
      if (bounds) expect(radius).toBeCloseTo(new Box3(new Vector3(...(bounds[0] as [number, number, number])), new Vector3(...(bounds[1] as [number, number, number]))).getSize(new Vector3()).length() * 0.015, 12);
    }
  });

  it("occludes only a standing camera and asks for one frame after a move", () => {
    const settled = vi.fn();
    const stillness = createWorld3dStillnessV1(settled, fixture.settleMs);
    const camera = new PerspectiveCamera();
    for (const frame of fixture.frames) {
      settled.mockClear();
      camera.position.set(frame.camera, 0, 10);
      camera.updateMatrixWorld();
      expect(stillness.observe(camera, frame.moving), frame.name).toBe(frame.occluded);
      vi.advanceTimersByTime(fixture.settleMs - 1);
      expect(settled, frame.name).not.toHaveBeenCalled();
      vi.advanceTimersByTime(1);
      expect(settled, frame.name).toHaveBeenCalledTimes(frame.settles ? 1 : 0);
      expect(vi.getTimerCount(), frame.name).toBe(0);
    }
  });

  it("draws depth without redrawing shadows, then occlusion, then multiplies the screen keeping its alpha", () => {
    const { gl, draws, size } = fakeRenderer();
    const scene = new Scene();
    const camera = new PerspectiveCamera();
    const pass = createWorld3dAmbientOcclusionPassV1();
    pass.apply(gl, scene, camera, 0.5);
    expect(draws).toHaveLength(3);
    const [depth, occlusion, composite] = draws as [Draw, Draw, Draw];
    expect(depth).toMatchObject({ scene, shadowAuto: false, autoClear: true });
    expect(depth.target!.depthTexture).toBeTruthy();
    expect(depth.target!.stencilBuffer).toBe(true);
    expect([depth.target!.width, depth.target!.height]).toEqual([800, 600]);
    expect(occlusion.target).not.toBeNull();
    expect(materialOf(occlusion).uniforms.radius!.value).toBe(0.5);
    expect(materialOf(occlusion).uniforms.depthMap!.value).toBe(depth.target!.depthTexture);
    expect(composite).toMatchObject({ target: null, autoClear: false });
    expect(materialOf(composite).uniforms.occlusionMap!.value).toBe(occlusion.target!.texture);
    expect(materialOf(composite)).toMatchObject({ blending: CustomBlending, blendSrc: ZeroFactor, blendDst: SrcColorFactor, blendSrcAlpha: ZeroFactor, blendDstAlpha: OneFactor, depthTest: false, depthWrite: false, toneMapped: false });
    expect([gl.autoClear, gl.getRenderTarget(), gl.shadowMap.autoUpdate, gl.shadowMap.needsUpdate]).toEqual([true, null, true, true]);
    size.width = 400;
    pass.apply(gl, scene, camera, 0.5);
    expect([draws[3]!.target!.width, draws[4]!.target!.width]).toEqual([400, 400]);
    pass.dispose();
  });

  it("releases targets, materials and the quad, and is safe to release unused", () => {
    createWorld3dAmbientOcclusionPassV1().dispose();
    const { gl, draws } = fakeRenderer();
    const pass = createWorld3dAmbientOcclusionPassV1();
    pass.apply(gl, new Scene(), new PerspectiveCamera(), 1);
    const released = vi.fn();
    const quad = draws[1]!.scene.children[0] as Mesh;
    for (const owned of [draws[0]!.target!, draws[1]!.target!, materialOf(draws[1]!), materialOf(draws[2]!), quad.geometry]) (owned as { addEventListener: (type: "dispose", listener: () => void) => void }).addEventListener("dispose", released);
    pass.dispose();
    expect(released).toHaveBeenCalledTimes(5);
  });

  it("follows the screen frame of the mounted scene, draws nothing while idle and leaves the scene as it was", () => {
    const scene = new Scene();
    const earlier = vi.fn();
    scene.onAfterRender = earlier;
    const invalidate = vi.fn();
    const { gl, draws } = fakeRenderer();
    root.state = { scene, invalidate, gl };
    const camera = new PerspectiveCamera();
    const view = render(createElement(World3dAmbientOcclusion, { radius: 0.5, moving: false }));
    expect(invalidate).toHaveBeenCalledTimes(1);
    gl.render(scene, camera);
    expect(draws).toHaveLength(1);
    vi.advanceTimersByTime(1000);
    expect(invalidate).toHaveBeenCalledTimes(2);
    gl.render(scene, camera);
    expect(draws).toHaveLength(5);
    vi.advanceTimersByTime(60_000);
    expect(invalidate).toHaveBeenCalledTimes(2);
    expect(vi.getTimerCount()).toBe(0);
    gl.setRenderTarget({} as never);
    gl.render(scene, camera);
    expect(draws).toHaveLength(6);
    gl.setRenderTarget(null);
    view.unmount();
    expect(scene.onAfterRender).toBe(earlier);
    expect(earlier).toHaveBeenCalled();
    expect(invalidate).toHaveBeenCalledTimes(3);
  });

  it("retires the bound depth target during loss and rebuilds it on restore", () => {
    const scene = new Scene();
    const camera = new PerspectiveCamera();
    const { gl, draws } = fakeRenderer();
    root.state = { scene, invalidate: vi.fn(), gl };
    const view = render(createElement(World3dAmbientOcclusion, { radius: 0.5, moving: false }));
    gl.render(scene, camera);
    gl.render(scene, camera);
    const depth = draws.find(draw => draw.target !== null)?.target;
    expect(depth).toBeDefined();
    const disposed = vi.fn();
    depth!.addEventListener("dispose", disposed);
    const lost = new Event("webglcontextlost", { cancelable: true });
    expect(gl.domElement.dispatchEvent(lost)).toBe(false);
    expect(disposed).toHaveBeenCalledOnce();
    draws.length = 0;
    gl.render(scene, camera);
    expect(draws).toHaveLength(1);
    draws.length = 0;
    gl.domElement.dispatchEvent(new Event("webglcontextrestored"));
    gl.render(scene, camera);
    expect(draws.find(draw => draw.target !== null)?.target).toBeTruthy();
    expect(draws.find(draw => draw.target !== null)?.target).not.toBe(depth);
    view.unmount();
    expect(disposed).toHaveBeenCalledOnce();
  });
});
