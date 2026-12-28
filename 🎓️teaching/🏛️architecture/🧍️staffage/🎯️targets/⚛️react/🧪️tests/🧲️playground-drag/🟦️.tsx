/** 🧲️ The playground page moves, duplicates, removes and undoes placements by keyboard, persists them, and offers the asset list of the loaded catalog.
 * The evaluator's drawing is replaced by a fixed scene so the case tests interaction only; real drawing is covered by the figure cases.
 * @see ./🥒️.feature — the scenarios */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { VIEWS } from "@teaching/staffage";
import type { Manifest } from "@teaching/staffage";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { CatalogStore, type CategoryDocument } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { AssetCard } from "../../🔨️modules/🗃️browse/🟦️.tsx";
import { PlaygroundPage } from "../../🔨️modules/🧪️playground/🟦️.tsx";
import { keyAction } from "../../🔨️modules/🧪️playground/🧲️keys/🟦️.ts";
import { playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { Asset } from "@teaching/staffage";

const walker: Asset = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🧫️fixtures/🚶️reference-walker/🔣️.json"), "utf8"));

vi.mock("../../🔨️modules/🧮️pipeline/🟦️.ts", async (original) => {
  const real = await original<typeof import("../../🔨️modules/🧮️pipeline/🟦️.ts")>();
  const scene = { widthMm: 20, heightMm: 40, background: null, layers: [], legends: [], metadata: { asset: "reference-walker", title: { en: "Reference walker", de: "Referenz-Fußgänger" }, query: { kind: "pose", pose: "stand" }, timeS: 0, view: "dark-line", style: "realistic", viewpoint: "elevation", scale: { denominator: 100 }, paperUnits: "mm", modelUnits: "m", mmPerMetre: 10, origin: { xMm: 10, yMm: 36 } } };
  return { ...real, frameOf: () => ({ scene }), inlineSvg: () => "<svg></svg>" };
});

vi.mock("@semio-tech/ui-react/chrome", async (original) => ({ ...(await original<Record<string, unknown>>()), Icon: () => null }));

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

const manifest = { $schema: "", version: "semio.staffage/v2", categories: [{ id: "humans", emoji: "", title: { en: "Humans", de: "Menschen" }, description: { en: "h", de: "h" }, folder: "humans" }], collections: [], entries: [{ id: walker.id, category: "humans", title: walker.title, heightM: walker.dimensions.heightM, widthM: walker.dimensions.widthM, powerW: 0, poses: [], clips: [], representations: { "500": "unavailable", "200": "authored", "100": "authored", "50": "authored" }, symbols: [], styles: ["realistic"], analytics: ["thermal", "structural"], exports: [], distinction: walker.summary, completion: "authored" }] } as unknown as Manifest;
const catalog = () => new CatalogStore({ manifest: async () => manifest, category: async () => ({ assets: [walker], revisions: {} }) satisfies CategoryDocument });

async function setup() {
  const source = catalog();
  await source.loadManifest();
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  store.dispatch({ type: "preferences-changed", patch: { motion: "reduced", language: "en" } });
  render(
    <ArchiveProvider language="en" t={translator("en")} catalog={source} store={store}>
      <PlaygroundPage view={{ opened: true, revealed: false }} />
    </ArchiveProvider>,
  );
  return store;
}

const placed = (store: ArchiveStore) => store.getSnapshot().playground.placements;

it("offers archive card actions through a button and keyboard", async () => {
  const source = catalog();
  await source.loadManifest();
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  render(<ArchiveProvider language="en" t={translator("en")} catalog={source} store={store}><AssetCard row={{ entry: manifest.entries[0]!, status: "ready", asset: walker }} /></ArchiveProvider>);
  const trigger = screen.getByRole("button", { name: "Actions for Reference walker" });
  fireEvent.click(trigger);
  fireEvent.click(screen.getByRole("menuitem", { name: /favorite/iu }));
  expect(store.getSnapshot().favorites).toContain(walker.id);
  fireEvent.keyDown(trigger, { key: "F10", shiftKey: true });
  expect(screen.getByRole("menuitem", { name: "Open" })).toBeTruthy();
  expect(screen.getByRole("menuitem", { name: /favorite/iu })).toBeTruthy();
});

describe("🧲️ keyboard model", () => {
  it("maps keys to actions with the stated step sizes", () => {
    const base = { shiftKey: false, altKey: false };
    expect(keyAction({ key: "ArrowRight", ...base })).toEqual({ kind: "move", deltaM: 0.1 });
    expect(keyAction({ key: "ArrowLeft", ...base, shiftKey: true })).toEqual({ kind: "move", deltaM: -1 });
    expect(keyAction({ key: "ArrowRight", ...base, altKey: true })).toEqual({ kind: "move", deltaM: 0.01 });
    expect(keyAction({ key: "Delete", ...base })?.kind).toBe("remove");
    expect(keyAction({ key: "d", ...base })?.kind).toBe("duplicate");
    expect(keyAction({ key: "]", ...base })).toEqual({ kind: "select", step: 1 });
    expect(keyAction({ key: "x", ...base })).toBeNull();
  });
});

describe("🧲️ playground page", () => {
  it("translates the entire route by keyboard and inspector, clamped to its farthest point", async () => {
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    const { lengthM } = store.getSnapshot().playground;
    const id = placed(store)[0]!.id;
    const initial = [{ xM: 6, zM: 1 }, { xM: lengthM - 0.25, zM: -1 }];
    act(() => store.dispatch({ type: "placement-changed", id, patch: { xM: 3, zM: 0, path: initial, autoTiming: true, speedMS: 2 } }));
    const figure = document.querySelector<HTMLElement>("[data-placement][data-x-m]")!;
    fireEvent.keyDown(figure, { key: "ArrowRight", shiftKey: true });
    expect(placed(store)[0]?.xM).toBe(3.25);
    expect(placed(store)[0]?.path).toEqual([{ xM: 6.25, zM: 1 }, { xM: lengthM, zM: -1 }]);
    const inspector = screen.getByRole("region", { name: /selected.*reference walker/iu });
    const sideways = within(inspector).getByRole("textbox", { name: /sideways position/iu });
    fireEvent.change(sideways, { target: { value: "0.5" } });
    fireEvent.blur(sideways);
    const travelled = [{ xM: 6.25, zM: 1.5 }, { xM: lengthM, zM: -0.5 }];
    expect(placed(store)[0]).toMatchObject({ zM: 0.5, path: travelled, autoTiming: true, speedMS: 2 });
    expect(playgroundFromParams(playgroundToParams(store.getSnapshot().playground))?.placements[0]?.path).toEqual(travelled);
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    expect(placed(store)[0]?.path).toEqual([{ xM: 6.25, zM: 1 }, { xM: lengthM, zM: -1 }]);
    window.location.hash = "";
  });
  it("previews the clamped route during the drag and commits that translation on release", async () => {
    vi.stubGlobal("PointerEvent", class extends MouseEvent { readonly pointerId: number; constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerId = init.pointerId ?? 0; } });
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    const { lengthM } = store.getSnapshot().playground;
    const id = placed(store)[0]!.id;
    const path = [{ xM: 6, zM: 1 }, { xM: lengthM - 0.25, zM: -1 }];
    act(() => store.dispatch({ type: "placement-changed", id, patch: { xM: 3, zM: 0, path } }));
    const stage = document.querySelector<HTMLElement>("[data-metre-px][data-viewpoint=plan]")!;
    const figure = stage.querySelector<HTMLElement>("[data-placement][data-x-m]")!;
    const route = stage.querySelector("polyline[stroke-dasharray]")!;
    const waypoint = screen.getByRole("button", { name: "Waypoint 1" });
    const before = parseFloat(waypoint.style.left);
    const metrePx = Number(stage.dataset.metrePx);
    fireEvent.pointerDown(figure, { button: 0, pointerId: 1, clientX: 100, clientY: 100 });
    fireEvent.pointerMove(figure, { pointerId: 1, clientX: 100 + metrePx, clientY: 100 });
    expect(route.getAttribute("transform")).toBe(`translate(${metrePx / 4} 0)`);
    expect(parseFloat(waypoint.style.left)).toBeCloseTo(before + metrePx / 4);
    expect(placed(store)[0]?.path).toEqual(path);
    fireEvent.pointerUp(figure, { pointerId: 1, clientX: 100 + metrePx, clientY: 100 });
    expect(route.hasAttribute("transform")).toBe(false);
    expect(placed(store)[0]?.path).toEqual([{ xM: 6.25, zM: 1 }, { xM: lengthM, zM: -1 }]);
    window.location.hash = "";
  });
  it("draws waypoints directly on the ground and undoes the last stroke", async () => {
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    fireEvent.click(screen.getByRole("button", { name: "Draw path" }));
    const ground = screen.getByRole("button", { name: "Add route waypoint on the plan" });
    expect(document.activeElement).toBe(ground);
    const { lengthM, depthM } = store.getSnapshot().playground;
    vi.spyOn(ground, "getBoundingClientRect").mockReturnValue(new DOMRect(100, 50, lengthM * 20, depthM * 20));
    fireEvent.click(ground, { clientX: 180, clientY: 50 + depthM * 10 - 30, detail: 1 });
    expect(placed(store)[0]?.path).toEqual([{ xM: 4, zM: 1.5 }]);
    expect(placed(store)[0]?.autoTiming).toBe(true);
    fireEvent.keyDown(ground, { key: "ArrowRight", shiftKey: true });
    fireEvent.click(ground, { detail: 0 });
    expect(placed(store)[0]?.path).toEqual([{ xM: 4, zM: 1.5 }, { xM: 5, zM: 1.5 }]);
    fireEvent.keyDown(ground, { key: "Escape" });
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Draw path" }));
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    expect(placed(store)[0]?.path).toEqual([{ xM: 4, zM: 1.5 }]);
    window.location.hash = "";
  });
  it("opens placement and selected waypoint actions with visible buttons", async () => {
    vi.stubGlobal("PointerEvent", class extends MouseEvent { readonly pointerId: number; readonly pointerType: string; constructor(type: string, init: PointerEventInit = {}) { super(type, init); this.pointerId = init.pointerId ?? 0; this.pointerType = init.pointerType ?? ""; } });
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    fireEvent.click(screen.getByRole("button", { name: "Placement actions" }));
    expect(screen.getByRole("menuitem", { name: "Duplicate" })).toBeTruthy();
    fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Placement actions" }));
    fireEvent.click(screen.getByRole("button", { name: "Add waypoint" }));
    const waypoint = screen.getByRole("button", { name: "Waypoint 1" });
    const path = placed(store)[0]!.path;
    fireEvent.pointerDown(waypoint, { pointerType: "touch", pointerId: 1, button: 0, clientX: 20, clientY: 20 });
    fireEvent.pointerUp(waypoint, { pointerType: "touch", pointerId: 1, button: 0, clientX: 20, clientY: 20 });
    expect(placed(store)[0]!.path).toBe(path);
    fireEvent.click(waypoint);
    fireEvent.click(screen.getByRole("button", { name: "Waypoint 1 actions" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Remove waypoint" }));
    expect(placed(store)[0]!.path).toHaveLength(0);
    window.location.hash = "";
  });
  it("selects a placement and exposes context actions", async () => {
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    const figure = document.querySelector<HTMLElement>("[data-placement][data-x-m]")!;
    fireEvent.contextMenu(figure);
    expect(figure.getAttribute("aria-pressed")).toBe("true");
    expect(figure.getAttribute("data-selected")).toBe("true");
    fireEvent.keyDown(screen.getByRole("menuitem", { name: "Duplicate" }), { key: "Escape" });
    expect(document.activeElement).toBe(figure);
    fireEvent.keyDown(figure, { key: "F10", shiftKey: true });
    fireEvent.click(screen.getByRole("menuitem", { name: "Duplicate" }));
    expect(placed(store)).toHaveLength(2);
    window.location.hash = "";
  });
  it("adds distinct phase boundaries and moves a timeline marker with the keyboard", async () => {
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    const id = placed(store)[0]!.id;
    act(() => store.dispatch({ type: "placement-changed", id, patch: { path: [{ xM: 4, zM: 0 }] } }));
    const add = screen.getByRole("button", { name: "Add clip phase" });
    await waitFor(() => expect((add as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(add); fireEvent.click(add);
    expect(placed(store)[0]!.phases?.map((phase) => phase.at)).toEqual([0.25, 0.5]);
    const marker = screen.getByRole("slider", { name: /^Phase 1:/u });
    fireEvent.keyDown(marker, { key: "ArrowRight" });
    expect(placed(store)[0]!.phases?.[0]?.at).toBe(0.26);
    expect(marker.getAttribute("aria-valuenow")).toBe("26");
    window.location.hash = "";
  });
  it("creates a path and edits a plan waypoint with the keyboard", async () => {
    window.location.hash = "#/playground/plan";
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    fireEvent.click(screen.getByRole("button", { name: "Add waypoint" }));
    const before = placed(store)[0]!.path![0]!.xM;
    fireEvent.keyDown(screen.getByRole("button", { name: "Waypoint 1" }), { key: "ArrowRight" });
    expect(placed(store)[0]!.path![0]!.xM).toBeCloseTo(before + 0.1);
    fireEvent.contextMenu(screen.getByRole("button", { name: "Waypoint 1" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Remove waypoint" }));
    expect(placed(store)[0]!.path).toHaveLength(0);
    window.location.hash = "";
  });
  it("shows the empty state, places an asset from the list, moves, duplicates, removes and undoes by keyboard", async () => {
    const store = await setup();
    expect(screen.getByText("Nothing placed yet")).toBeTruthy();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    expect(placed(store)).toHaveLength(1);
    const start = placed(store)[0]!.xM;
    const figure = () => document.querySelector<HTMLElement>("[data-placement]")!;
    fireEvent.keyDown(figure(), { key: "ArrowRight" });
    expect(placed(store)[0]!.xM).toBeCloseTo(start + 0.1, 9);
    fireEvent.keyDown(figure(), { key: "ArrowRight", shiftKey: true });
    expect(placed(store)[0]!.xM).toBeCloseTo(start + 1.1, 9);
    fireEvent.keyDown(figure(), { key: "ArrowLeft", altKey: true });
    expect(placed(store)[0]!.xM).toBeCloseTo(start + 1.09, 9);
    fireEvent.keyDown(figure(), { key: "Home" });
    expect(placed(store)[0]!.xM).toBe(0);
    fireEvent.keyDown(figure(), { key: "d" });
    expect(placed(store)).toHaveLength(2);
    fireEvent.keyDown(document.querySelectorAll<HTMLElement>("[data-placement]")[1]!, { key: "Delete" });
    expect(placed(store)).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    expect(placed(store)).toHaveLength(2);
    fireEvent.click(screen.getByRole("button", { name: "Redo" }));
    expect(placed(store)).toHaveLength(1);
  });

  it("announces actions politely and keeps the composition after a remount", async () => {
    const store = await setup();
    fireEvent.click(await screen.findByRole("button", { name: /^Reference walker [0-9.]+ m/u }));
    await waitFor(() => expect(document.querySelector("[aria-live=polite]")!.textContent).toMatch(/Placed Reference walker/u));
    cleanup();
    const source = catalog();
    await source.loadManifest();
    render(
      <ArchiveProvider language="de" t={translator("de")} catalog={source} store={store}>
        <PlaygroundPage view={{ opened: true, revealed: false }} />
      </ArchiveProvider>,
    );
    expect(within(document.body).getAllByText(/Standlinie/u).length).toBeGreaterThan(0);
    expect(placed(store)).toHaveLength(1);
  });
});
