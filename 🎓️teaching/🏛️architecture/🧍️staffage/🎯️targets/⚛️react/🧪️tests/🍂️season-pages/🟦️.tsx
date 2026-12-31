/** 🍂️ One plant on two dates of the arrival fixture reaches every page: the overview tile, the category tile, the comparison and both playgrounds name the stage and draw another picture.
 * @see ./🥒️.feature — the scenarios */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { useEffect } from "react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { VIEWS, type Asset, type Manifest } from "@teaching/staffage";
import { loadGlb, validateGlb } from "../../../../🧪️tests/🧰️support/🧊️.ts";
import { loadStations, startingConditions, stationOf, type Conditions } from "../../🔨️modules/🌍️conditions/🟦️.ts";
import { liveConditions } from "../../🔨️modules/🌍️conditions/📡️live/🟦️.ts";
import { loadedEngine, loadEngine } from "../../🔨️modules/🌍️conditions/🍂️engine/🚪️gate/🟦️.ts";
import { ArchiveProvider, useArchive, useRows } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { CatalogStore, bundledCatalog } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { RootLevel } from "../../🔨️modules/🏠️overview/🟦️.tsx";
import { Frieze } from "../../🔨️modules/🏠️overview/🖥️desktop/🟦️.tsx";
import { AssetCard } from "../../🔨️modules/🗃️browse/🟦️.tsx";
import { ComparePage } from "../../🔨️modules/⚖️compare/🟦️.tsx";
import { PlaygroundPage } from "../../🔨️modules/🧪️playground/🟦️.tsx";
import { encodePlaygroundModel } from "../../🔨️modules/🧪️playground/📤️export/🧊️model/⚙️encode/🟦️.ts";

vi.mock("@semio-tech/ui-react/chrome", async (original) => ({ ...(await original<Record<string, unknown>>()), Icon: () => null }));

const staffage = resolve(import.meta.dirname, "../../../..");
const json = (path: string) => JSON.parse(readFileSync(resolve(staffage, path), "utf8"));
const arrival: { readonly asset: string; readonly station: string; readonly dates: readonly { readonly day: number; readonly stage: string }[] } = json("🧫️fixtures/🌍️conditions/🔣️.json").arrival;
const plant: Asset = json(`🗂️catalog/🌳️vegetation/${arrival.asset}/🔣️.json`).asset;
const [winter, summer] = arrival.dates as [(typeof arrival.dates)[number], (typeof arrival.dates)[number]];
const tagOf = (date: { readonly day: number }): string => `${arrival.station}-d${date.day}`;
const conditionsOn = (day: number): Conditions => startingConditions(day, stationOf(arrival.station));
const decode = (bytes: Uint8Array): string => new TextDecoder().decode(bytes);

beforeAll(async () => void (await loadStations()));
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
  window.location.hash = "";
});

async function catalogOfOne(): Promise<CatalogStore> {
  const all = await bundledCatalog.manifest();
  const manifest = { ...all, entries: all.entries.filter((entry) => entry.id === arrival.asset), collections: [] } as Manifest;
  const catalog = new CatalogStore({ manifest: async () => manifest, category: async (entry) => (entry.id === "vegetation" ? { assets: [plant], revisions: {} } : null) });
  await catalog.loadManifest();
  return catalog;
}

async function mount(page: (catalog: CatalogStore) => React.ReactElement, day: number | null, hash = "") {
  window.location.hash = hash;
  const catalog = await catalogOfOne();
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  store.dispatch({ type: "preferences-changed", patch: { language: "en", motion: "reduced", ...(day === null ? {} : { conditions: conditionsOn(day) }) } });
  const rendered = render(<ArchiveProvider language="en" t={translator("en")} catalog={catalog} store={store}>{page(catalog)}</ArchiveProvider>);
  const turnTo = (next: number): void => act(() => {
    const live = liveConditions(store);
    live.set(conditionsOn(next));
    live.settle();
  });
  return { ...rendered, store, catalog, turnTo };
}

const seasonOf = (element: Element | null): string => element?.getAttribute("data-season") ?? "";
const inkOf = (element: Element): string => [...element.querySelectorAll("path")].map((path) => path.getAttribute("d")).join("|");

function sized(): void {
  vi.stubGlobal("ResizeObserver", class {
    readonly callback: ResizeObserverCallback;
    constructor(callback: ResizeObserverCallback) {
      this.callback = callback;
    }
    observe(): void { this.callback([{ contentRect: { width: 480, height: 240 } } as ResizeObserverEntry], this as never); }
    unobserve(): void {}
    disconnect(): void {}
  });
}

function Tile({ catalog }: { readonly catalog: CatalogStore }) {
  const { rows } = useRows();
  const entry = rows.find((row) => row.entry.id === arrival.asset)?.entry;
  useEffect(() => void (entry && catalog.loadPreview(entry, new AbortController().signal)), [catalog, entry?.id]);
  return <Frieze still="vegetation" rows={rows.filter((row) => row.status === "ready")} label="vegetation" ticks={false} />;
}

function Card() {
  const { rows } = useRows();
  const { catalog } = useArchive();
  const row = rows.find((candidate) => candidate.entry.id === arrival.asset);
  useEffect(() => void (row && catalog.loadPreview(row.entry, new AbortController().signal)), [catalog, row?.entry.id]);
  return row === undefined ? null : <AssetCard row={row} />;
}

describe("🏠️ the overview tile", () => {
  const spans = (): void => {
    const element = document.createElement("script");
    element.type = "application/json";
    element.id = "staffage-still-spans";
    element.textContent = JSON.stringify({ "vegetation-wide": [{ id: arrival.asset, minX: -0.6, width: 1.2, height: 0.9, lane: null, root: 0 }] });
    document.body.append(element);
  };
  const tile = (catalog: CatalogStore) => <Tile catalog={catalog} />;

  it("keeps the prebuilt still without conditions and loads nothing of the season, then follows the day", async () => {
    sized();
    spans();
    const { container, turnTo } = await mount(tile, null);
    const slot = await waitFor(() => container.querySelector(`[data-preview-slot="${arrival.asset}"]`)!);
    await waitFor(() => expect(slot.querySelector("[data-placed] path")).toBeTruthy(), { timeout: 30_000 });
    expect(slot.querySelector("[data-still]")).toBeTruthy();
    expect(seasonOf(slot)).toBe("");
    expect(loadedEngine()).toBeNull();
    const drawn: string[] = [];
    for (const date of [winter, summer]) {
      turnTo(date.day);
      await waitFor(() => expect(seasonOf(slot)).toMatch(new RegExp(`^${date.stage}-`, "u")), { timeout: 30_000 });
      expect(slot.querySelector("[data-still]")).toBeNull();
      await waitFor(() => expect(inkOf(slot)).not.toBe(drawn.at(-1) ?? ""), { timeout: 30_000 });
      drawn.push(inkOf(slot));
    }
    expect(drawn[0]).not.toBe(drawn[1]);
  });
});

describe("📱️ the phone overview", () => {
  it("keeps its prebuilt stills without conditions and draws the plants of the day with them", async () => {
    const { container, turnTo } = await mount(() => <RootLevel breakpoint="mobile" route={{ page: "overview" }} />, null);
    expect(await screen.findByRole("button", { name: translator("en")("season.title") }, { timeout: 30_000 })).toBeTruthy();
    expect(container.querySelector('[data-still="vegetation"]')).toBeTruthy();
    expect(container.querySelector("[data-season-tile]")).toBeNull();
    turnTo(winter.day);
    await waitFor(() => expect(seasonOf(container.querySelector(`[data-season-tile] [data-preview="${arrival.asset}"]`))).toMatch(new RegExp(`^${winter.stage}-`, "u")), { timeout: 60_000 });
    expect(container.querySelector('[data-still="vegetation"]')).toBeNull();
  });
});

describe("📄️ the pages", () => {
  it("draws the category tile as it is on the day and names its stage", async () => {
    const { container, turnTo } = await mount(() => <Card />, winter.day);
    const habitat = (await loadEngine()).habitatOf(plant.id)!;
    const drawn: string[] = [];
    for (const date of [winter, summer]) {
      turnTo(date.day);
      const title = habitat.calendar.find((stage) => stage.id === date.stage)!.title.en;
      await waitFor(() => {
        const preview = container.querySelector(`[data-preview="${arrival.asset}"]`);
        expect(seasonOf(preview)).toMatch(new RegExp(`^${date.stage}-`, "u"));
        expect(inkOf(preview!)).not.toBe(drawn.at(-1) ?? "");
        expect(container.textContent).toContain(title);
      }, { timeout: 30_000 });
      drawn.push(inkOf(container.querySelector(`[data-preview="${arrival.asset}"]`)!));
    }
    expect(drawn[0]).not.toBe(drawn[1]);
  });

  it("draws every comparison pane as it is on the day and says so", async () => {
    const hash = `#/compare?p=${arrival.asset}~dark-line&p=${arrival.asset}~light-line`;
    const { container, turnTo } = await mount(() => <ComparePage view={{ opened: true, revealed: false }} />, winter.day, hash);
    const habitat = (await loadEngine()).habitatOf(plant.id)!;
    const drawn: string[] = [];
    for (const date of [winter, summer]) {
      turnTo(date.day);
      const title = habitat.calendar.find((stage) => stage.id === date.stage)!.title.en;
      await waitFor(() => {
        const panes = [...container.querySelectorAll("[data-compare-figure]")];
        expect(panes).toHaveLength(2);
        for (const pane of panes) expect(pane.closest("[data-compare-pane]")!.textContent).toContain(title);
      }, { timeout: 60_000 });
      drawn.push(inkOf(container.querySelector("[data-compare-figure]")!));
    }
    expect(drawn[0]).not.toBe(drawn[1]);
  });
});

describe("🧪️ the playground", () => {
  const placed = async (hash: string) => {
    const made: { blob: Blob; name: string }[] = [];
    const blobs: Blob[] = [];
    vi.stubGlobal("URL", class extends URL {
      static createObjectURL(blob: Blob) { blobs.push(blob); return "blob:staffage-export"; }
      static revokeObjectURL() {}
    });
    vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) { made.push({ blob: blobs.at(-1)!, name: this.download }); });
    const mounted = await mount(() => <PlaygroundPage view={{ opened: true, revealed: false }} />, winter.day, hash);
    act(() => mounted.store.dispatch({ type: "placement-added", placement: { id: "one", asset: plant.id, xM: 2, pick: null, offsetS: 0, mirrored: false, zM: 0, yawDeg: 0, startS: 0, durationS: null, speed: 1, loop: true, holdS: null, holdRouteS: null } as never }));
    return { ...mounted, made };
  };

  it("exports the section with the plant of the day", async () => {
    const { turnTo, made, store, catalog } = await placed("#/playground");
    const files: string[] = [];
    for (const date of [winter, summer]) {
      turnTo(date.day);
      const button = (): HTMLButtonElement => screen.getByRole("button", { name: "Quick export SVG" }) as HTMLButtonElement;
      await waitFor(() => expect(button().disabled, JSON.stringify([store.getSnapshot().playground.placements, catalog.getSnapshot().rows.map((row) => row.status)])).toBe(false), { timeout: 60_000 });
      const before = made.length;
      fireEvent.click(button());
      await waitFor(() => expect(made.length).toBeGreaterThan(before), { timeout: 60_000 });
      expect(made.at(-1)!.name).toBe(`staffage-playground_elevation_dark-line_1-100_${tagOf(date)}.svg`);
      files.push(decode(await read(made.at(-1)!.blob)));
      expect(files.at(-1)).toContain("Zurich");
    }
    const [first, second] = files.map((markup) => inkOf(new DOMParser().parseFromString(markup, "image/svg+xml").documentElement));
    expect(first).not.toBe(second);
  });

  it("exports the 3D scene with the plant of the day", async () => {
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 640, bottom: 400, width: 640, height: 400, toJSON: () => ({}) });
    vi.stubGlobal("Worker", class {
      onmessage?: (event: { data: unknown }) => void;
      onerror?: (event: { message: string }) => void;
      postMessage(request: { document: Parameters<typeof encodePlaygroundModel>[0]; format: Parameters<typeof encodePlaygroundModel>[1] } & Parameters<typeof encodePlaygroundModel>[2]) {
        const { document: model, format, ...options } = request;
        queueMicrotask(() => {
          try {
            this.onmessage?.({ data: { type: "done", bytes: new Uint8Array(encodePlaygroundModel(model, format, { ...options, report: () => undefined })).slice().buffer } });
          } catch (error) {
            this.onerror?.({ message: String(error) });
          }
        });
      }
      terminate() {}
    });
    const { turnTo, made, container } = await placed("#/playground/3d");
    const files: Uint8Array[] = [];
    for (const date of [winter, summer]) {
      turnTo(date.day);
      const button = (): HTMLButtonElement => screen.getByRole("button", { name: translator("en")("playground.export.quickGlb") }) as HTMLButtonElement;
      await waitFor(() => {
        expect(container.querySelector("[data-model-playground]")?.getAttribute("data-state")).toBe("ready");
        expect(button().disabled).toBe(false);
      }, { timeout: 90_000, interval: 500 });
      const before = made.length;
      fireEvent.click(button());
      await waitFor(() => expect(made.length).toBeGreaterThan(before), { timeout: 60_000 });
      expect(made.at(-1)!.name).toContain(`_${tagOf(date)}.glb`);
      const bytes = await read(made.at(-1)!.blob);
      expect((await validateGlb(bytes)).errors).toBe(0);
      expect(decode(bytes)).toContain("Zurich");
      files.push(bytes);
    }
    expect(vertices(await loadGlb(files[0]!))).not.toBe(vertices(await loadGlb(files[1]!)));
  });
});

/** 📖️ The bytes of a jsdom blob, which has no readers of its own. */
function read(blob: Blob): Promise<Uint8Array> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(new Uint8Array(reader.result as ArrayBuffer));
    reader.onerror = () => reject(reader.error);
    reader.readAsArrayBuffer(blob);
  });
}

function vertices(gltf: Awaited<ReturnType<typeof loadGlb>>): number {
  let count = 0;
  for (const scene of gltf.scenes) scene.traverse((node) => (count += (node as { geometry?: { attributes: { position: { count: number } } } }).geometry?.attributes.position.count ?? 0));
  return count;
}
