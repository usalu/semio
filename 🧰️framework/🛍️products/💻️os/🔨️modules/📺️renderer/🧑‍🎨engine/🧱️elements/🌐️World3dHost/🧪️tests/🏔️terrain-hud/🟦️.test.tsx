// @vitest-environment jsdom
/** 🏔️ The terrain HUD mounted by the real host: legend, readout, compass and measure panel, and every key acting once. Only WebGL and the wasm session are replaced; the pointer moves where r3f receives it, its canvas being deaf. */
import { createElement, useEffect, type ReactNode } from "react";
import { act, cleanup, fireEvent, render, within } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import fixture from "../../../🗺️WorldTerrainLayer/📏️measure/🧪️tests/🔣️.json" with { type: "json" };

const seen = vi.hoisted(() => ({ views: [] as string[], events: null as HTMLElement | null }));

vi.mock("@react-three/fiber", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const three = await import("three");
  const camera = new three.PerspectiveCamera(45, 4 / 3, 0.1, 1000);
  const events = (seen.events = document.createElement("div"));
  const canvas = events.appendChild(document.createElement("canvas"));
  canvas.style.pointerEvents = "none";
  canvas.getBoundingClientRect = () => ({ left: 0, top: 0, width: 800, height: 600 }) as DOMRect;
  const state = { camera, gl: { domElement: canvas, localClippingEnabled: false }, events: { connected: events }, scene: new three.Scene(), size: { width: 800, height: 600 }, raycaster: new three.Raycaster(), invalidate: () => {}, setEvents: () => {}, clock: { elapsedTime: 0 }, get: () => ({ camera, controls: null, events: {} }) };
  return { ...actual, useFrame: () => {}, useThree: (selector?: (value: typeof state) => unknown) => (selector ? selector(state) : state), useLoader: () => null };
});

vi.mock("@semio-tech/framework/infinite/world/r3f", async (importOriginal) => {
  const actual = (await importOriginal()) as Record<string, unknown>;
  const Through = ({ children }: { children?: ReactNode }) => createElement("div", null, children);
  const none = () => null;
  return {
    ...actual,
    WorldCanvas: ({ children, overlay }: { children?: ReactNode; overlay?: ReactNode }) => createElement("div", null, overlay, children),
    WorldOrbitGated: none,
    WorldOrbitViewControls: none,
    WorldProjectionRig: none,
    WorldOrbitViewSnapGateProvider: Through,
    WorldLodBridge: Through,
    WorldVolumeLayer: none,
    WorldReferenceLayer: none,
  };
});

vi.mock("../../🌤️view-environment/🟦️.ts", async (importOriginal) => ({ ...((await importOriginal()) as object), worldWebglAvailable: () => true }));

vi.mock("../../../🪪️WasmSessionLoader/🟦️.tsx", async (importOriginal) => ({
  ...((await importOriginal()) as object),
  createTerrainSession: async () => ({ set_project_origin() {}, set_exaggeration() {}, set_sun() {}, set_elevation_grid_json: () => true, pickElevationGridJson: () => JSON.stringify({ sample: [1, 1], coordinates: [5.51, 50.51] }), visible_terrain_tiles_json: () => "[]", terrain_origin_elevation: () => undefined, evict_terrain_tile() {}, free() {} }),
}));

vi.mock("../../../🗺️WorldTerrainLayer/🧭️compass/🎥️flight/🟦️.tsx", () => ({
  WorldTerrainCompassFlight: ({ store }: { store: { pilot(pilot: (view: string) => void): () => void } }) => {
    useEffect(() => store.pilot((view) => seen.views.push(view)), [store]);
    return null;
  },
}));

const { World3dHost } = await import("../../🟦️.tsx");

afterEach(cleanup);

const terrainJson = JSON.stringify({ elevationGrid: fixture.grid, elevationRange: [100, 200], attribution: { label: "Terrain source", url: "https://example.org/terrain" } });

test("legend, readout, compass and measure panel are mounted once, and each key acts once", async () => {
  document.documentElement.lang = "en";
  const world3d = { cameraJson: JSON.stringify({ position: [6, -6, 4], target: [0, 0, 0], fov: 45 }), meshesJson: "[]", instancesJson: "[]", selectionJson: JSON.stringify({ method: "rectangle", mode: "replace", ids: [], hoveredId: null }), vorticesJson: "[]", attractionsJson: "[]", terrainJson, interactionJson: JSON.stringify({ activeUtility: "terrainMeasure" }) };
  const host3d = createElement(World3dHost as never, { node: { type: "componentScene", surfaceId: "surface", controllerId: "controller", componentKind: "world-3d", world3d }, onAction: () => Promise.resolve() });
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const view = render(<ShellScopeProvider scope={scope}><div data-slot="window" data-active="true">{host3d}</div></ShellScopeProvider>);
  await act(async () => {});
  const huds = view.container.querySelectorAll("[data-slot=terrain-hud]");
  expect(huds).toHaveLength(1);
  const hud = within(huds[0] as HTMLElement);
  for (const slot of ["terrain-legend", "terrain-compass", "terrain-measure", "terrain-water-control"]) expect(view.container.querySelectorAll(`[data-slot=${slot}]`), slot).toHaveLength(1);
  expect(hud.getByRole("link", { name: "Terrain source" })).toBeTruthy();

  await act(async () => {
    fireEvent(seen.events!, new MouseEvent("pointermove", { bubbles: true, clientX: 400, clientY: 300 }));
    await new Promise((resolve) => setTimeout(resolve, 100));
  });
  expect(view.container.querySelector("[data-slot=terrain-readout]")!.textContent).toContain("Latitude50.51000°");

  const hudRoot = huds[0] as HTMLElement;
  expect(hudRoot.className).toContain("right-0");
  expect(hudRoot.className).not.toContain("left-");
  const readout = hudRoot.querySelector("[data-slot=terrain-readout]")!;
  expect(readout.nextElementSibling!.getAttribute("data-slot")).toBe("terrain-compass");
  expect(hudRoot.lastElementChild!.contains(hud.getByRole("link", { name: "Terrain source" }))).toBe(true);
  expect([...hudRoot.querySelectorAll("[data-slot=terrain-hud-scroll] > *")].map((element) => element.getAttribute("data-slot"))).toEqual(["terrain-measure", "terrain-legend"]);
  expect(view.container.querySelectorAll("[data-world-lower-overlay-rail]")).toHaveLength(1);

  const host = view.container.querySelector<HTMLElement>(".semio-world-3d-host")!;
  host.focus();
  fireEvent.keyDown(host, { code: "Digit3", key: "#", shiftKey: true });
  fireEvent.keyDown(host, { code: "Digit3", key: "#", shiftKey: true, repeat: true });
  fireEvent.keyDown(host, { code: "KeyN", key: "N", shiftKey: true });
  fireEvent.keyDown(host, { code: "Digit3", key: "3" });
  fireEvent.keyDown(host, { code: "KeyN", key: "n" });
  expect(seen.views).toEqual(["top", "north-up"]);

  for (const longitude of ["5.5", "5.51", "5.52"]) {
    fireEvent.change(hud.getByLabelText("Latitude"), { target: { value: "50.51" } });
    fireEvent.change(hud.getByLabelText("Longitude"), { target: { value: longitude } });
    fireEvent.click(hud.getByRole("button", { name: "Add point" }));
  }
  const points = () => view.container.querySelectorAll("[data-slot=terrain-measure] ol li").length;
  expect(points()).toBe(3);
  fireEvent.keyDown(host, { key: "Backspace", code: "Backspace" });
  expect(points()).toBe(2);
  fireEvent.keyDown(host, { key: "Escape", code: "Escape" });
  expect(points()).toBe(0);
});
