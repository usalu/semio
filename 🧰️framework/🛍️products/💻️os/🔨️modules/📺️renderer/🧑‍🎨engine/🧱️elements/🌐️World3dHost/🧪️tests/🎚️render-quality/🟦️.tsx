/** 🎚️ Render quality laws over `🧫️fixtures/🎚️render-quality.json`: profiles, frame-time adaptation, the persisted choice and its accessible control. */
import "../🧊️scene-refs/🟦️.ts";
import { getAllByRole, getByRole } from "@testing-library/dom";
import { act, cleanup, fireEvent, render, renderHook } from "@testing-library/react";
import { createElement, type ReactNode } from "react";
import { createBrowserStoragePort, createMemoryStoragePort } from "@semio-tech/framework";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../../🧫️fixtures/🎚️render-quality.json" with { type: "json" };
import { readWorld3dQualityV1, subscribeWorld3dQualityV1, world3dFrameMonitorV1, world3dFrameSampleV1, world3dQualityProfileV1, writeWorld3dQualityV1, type World3dQualityLevelV1, type World3dQualityTierV1 } from "../../🎚️render-quality/🟦️.ts";
import { useWorld3dRenderQualityV1, World3dRenderQualityChoice } from "../../🎚️render-quality/🎛️control/🟦️.tsx";
import { World3dHost } from "../../🟦️.tsx";

const canvas = vi.hoisted(() => ({ props: {} as Record<string, unknown>, datum: null as unknown }));

vi.mock("../../🌤️view-environment/🟦️.ts", async (original) => ({ ...await original<typeof import("../../🌤️view-environment/🟦️.ts")>(), worldWebglAvailable: () => true }));

vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const state = { events: { connected: document.createElement("canvas") }, camera: new three.PerspectiveCamera(), gl: { domElement: { clientWidth: 800, clientHeight: 800 } }, scene: new three.Scene(), size: { width: 800, height: 800 }, raycaster: new three.Raycaster(), invalidate: () => {}, clock: { elapsedTime: 0 } };
  return { ...actual, useFrame: () => {}, useThree: (selector?: (value: typeof state) => unknown) => (selector ? selector(state) : state), useLoader: () => null };
});

vi.mock("@semio-tech/framework/infinite/world/r3f", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const passthrough = ({ children }: { children?: ReactNode }) => createElement("div", null, children);
  return {
    ...actual,
    WorldCanvas: ({ children, overlay, ...props }: { children?: ReactNode; overlay?: ReactNode }) => { canvas.props = props; return createElement("div", null, overlay, children); },
    WorldOrbitGated: () => null,
    WorldOrbitViewControls: () => null,
    WorldProjectionRig: () => null,
    WorldOrbitViewSnapGateProvider: passthrough,
    WorldLodBridge: ({ children, gridDatum }: { children?: ReactNode; gridDatum?: unknown }) => { canvas.datum = gridDatum; return createElement("div", null, children); },
    WorldVolumeLayer: () => null,
    WorldReferenceLayer: () => null,
  };
});

const floatingScene = createElement(World3dHost as never, {
  node: {
    type: "componentScene",
    surfaceId: "quality-window",
    controllerId: "quality-app",
    componentKind: "world-3d",
    world3d: {
      cameraJson: JSON.stringify({ position: [10, -10, 10], target: [0, 0, 0], zoom: 1, fov: 45 }),
      meshesJson: JSON.stringify([{ id: "box", data: { positions: [0, 0, 2, 1, 0, 2, 0, 1, 3], normals: [0, 0, 1, 0, 0, 1, 0, 0, 1], indices: [0, 1, 2] } }]),
      instancesJson: JSON.stringify([{ id: "a", meshId: "box" }]),
      selectionJson: "{}",
      vorticesJson: "[]",
      attractionsJson: "[]",
      interactionJson: '{"activeUtility":"select"}',
    },
  },
  onAction: () => Promise.resolve(),
});

describe("🎚️ world 3d render quality", () => {
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("derives pixel ratio, shadows and edges from level, tier and navigation", () => {
    for (const { level, tier, navigating, headroom, ...expected } of fixture.profiles) expect(world3dQualityProfileV1(level as World3dQualityLevelV1, tier as World3dQualityTierV1, navigating, headroom)).toEqual(expected);
  });

  it("adapts the tier to measured frame times", () => {
    for (const { name, runs, tier, headroom } of fixture.frames) {
      let monitor = world3dFrameMonitorV1();
      for (const run of runs) for (let at = 0; at < run.count; at += 1) monitor = world3dFrameSampleV1(monitor, run.ms);
      expect(monitor.tier, name).toBe(tier);
      expect(monitor.headroom, name).toBe(headroom);
    }
  });

  it("persists the choice, tells every window and ignores a foreign stored value", () => {
    const storage = createMemoryStoragePort();
    const heard = vi.fn();
    const stop = subscribeWorld3dQualityV1(heard);
    expect(readWorld3dQualityV1(storage)).toBe("auto");
    writeWorld3dQualityV1(storage, "low");
    expect(storage.get(fixture.storageKey)).toBe("low");
    expect(readWorld3dQualityV1(storage)).toBe("low");
    expect(heard).toHaveBeenCalledTimes(1);
    stop();
    storage.set(fixture.storageKey, "ultra");
    expect(readWorld3dQualityV1(storage)).toBe("auto");
  });

  it("lowers quality while navigating, restores it when still and applies a new tier only then", () => {
    vi.useFakeTimers();
    const storage = createMemoryStoragePort();
    const view = renderHook(({ navigating }) => useWorld3dRenderQualityV1(storage, navigating), { initialProps: { navigating: false } });
    expect(view.result.current.profile.dpr).toEqual([1, 2]);
    view.rerender({ navigating: true });
    expect(view.result.current.profile.dpr).toBe(1);
    act(() => { for (let at = 0; at < 40; at += 1) view.result.current.sample(60); });
    expect(view.result.current.tier).toBe("high");
    view.rerender({ navigating: false });
    expect(view.result.current.profile.dpr).toBe(1);
    act(() => void vi.advanceTimersByTime(400));
    expect(view.result.current.tier).toBe("low");
    expect(view.result.current.profile).toMatchObject({ dpr: [1, 1], shadows: false });
  });

  it("allows ambient occlusion on automatic only after fast frames were measured", () => {
    vi.useFakeTimers();
    const storage = createMemoryStoragePort();
    const view = renderHook(({ navigating }) => useWorld3dRenderQualityV1(storage, navigating), { initialProps: { navigating: false } });
    expect(view.result.current.profile.ambientOcclusion).toBe(false);
    view.rerender({ navigating: true });
    act(() => { for (let at = 0; at < 20; at += 1) view.result.current.sample(16.7); });
    view.rerender({ navigating: false });
    act(() => void vi.advanceTimersByTime(400));
    expect(view.result.current.profile.ambientOcclusion).toBe(true);
  });

  it("drives the canvas of a scene without a sun: soft shadows, authored colours, grid under the model, and follows the chosen level", () => {
    localStorage.clear();
    const view = render(floatingScene);
    const host = view.container.querySelector(".semio-world-3d-host")!;
    expect(canvas.props).toMatchObject({ shadows: "percentage", dpr: [1, 2], gl: { toneMapping: 0, stencil: true } });
    expect(canvas.datum).toEqual([0, 0, 2]);
    expect(host.getAttribute("data-shadows")).toBe("on");
    expect(view.container.querySelectorAll("shadowMaterial")).toHaveLength(1);
    expect(host.getAttribute("data-ambient-occlusion")).toBe("off");
    act(() => writeWorld3dQualityV1(createBrowserStoragePort(), "high"));
    expect(host.getAttribute("data-ambient-occlusion")).toBe("on");
    act(() => writeWorld3dQualityV1(createBrowserStoragePort(), "low"));
    expect(host.getAttribute("data-render-quality")).toBe("low:high");
  });

  it("offers a named radio group in English and German", () => {
    for (const [locale, words] of Object.entries(fixture.labels)) {
      const chosen = vi.fn();
      const view = render(createElement(World3dRenderQualityChoice, { id: `quality-${locale}`, level: "auto", tier: "medium", locale, onLevel: chosen }));
      expect(getByRole(view.container, "group", { name: words[0] })).toBeTruthy();
      const radios = getAllByRole(view.container, "radio") as HTMLInputElement[];
      expect(radios.map((radio) => radio.labels![0]!.textContent)).toEqual(words.slice(1));
      expect(radios.map((radio) => radio.checked)).toEqual([true, false, false, false]);
      expect(getByRole(view.container, "status").textContent).toContain(words[3]);
      fireEvent.click(radios[1]!);
      expect(chosen).toHaveBeenCalledWith("low");
      view.unmount();
    }
  });
});
