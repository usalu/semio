/** 🧪️ The three playgrounds share one scene: tabs with addresses, one placement in every tab, per-figure and global playback, the timeline's keyboard sliders, the 3D scene's progress, cancel and readiness, and a catalog that changes under the page.
 * The 3D viewer runs on its software rasteriser here (jsdom has no WebGL2); the WebGL2 path is checked in a real browser.
 * @see ./🥒️.feature — the scenarios */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { VIEWS } from "@teaching/staffage";
import type { Asset, Manifest, RenditionDocument, StyleDocument } from "@teaching/staffage";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { CatalogStore, type CategoryDocument, type CatalogSource } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { PlaygroundPage } from "../../🔨️modules/🧪️playground/🟦️.tsx";
import { exportComposition, prepareCompositionPdf } from "../../🔨️modules/🧪️playground/📤️export/🟦️.ts";
import { writePdfComposition } from "../../../../🔨️modules/📤️export/📕️pdf/🟦️.ts";
import { sampleFigure } from "../🧰️support/🧰️.ts";

vi.mock("@semio-tech/ui-react/chrome", async (original) => ({ ...(await original<Record<string, unknown>>()), Icon: () => null }));

const entryOf = (asset: Asset) => ({ id: asset.id, category: "humans", title: asset.title, heightM: asset.dimensions.heightM, widthM: asset.dimensions.widthM, powerW: 0, poses: [], clips: [], representations: { "500": "authored", "200": "authored", "100": "authored", "50": "authored" }, symbols: [], styles: ["realistic"], analytics: ["thermal", "structural"], exports: [], distinction: asset.summary, completion: "authored" });
const manifest = { $schema: "", version: "semio.staffage/v2", categories: [{ id: "humans", emoji: "", title: { en: "Humans", de: "Menschen" }, description: { en: "h", de: "h" }, folder: "humans" }], collections: [], entries: [entryOf(sampleFigure)] } as unknown as Manifest;

let current: Asset = sampleFigure;
const catalog = (): CatalogStore => new CatalogStore({ manifest: async () => manifest, category: async () => ({ assets: [current], revisions: {} }) satisfies CategoryDocument });

beforeEach(() => {
  current = sampleFigure;
  window.location.hash = "";
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 640, bottom: 400, width: 640, height: 400, toJSON: () => ({}) });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  window.location.hash = "";
});

async function setup(hash = "#/playground", language: "en" | "de" = "en", source = catalog()) {
  window.location.hash = hash;
  await source.loadManifest();
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  store.dispatch({ type: "preferences-changed", patch: { motion: "reduced", language } });
  render(
    <ArchiveProvider language={language} t={translator(language)} catalog={source} store={store}>
      <PlaygroundPage view={{ opened: true, revealed: false }} />
    </ArchiveProvider>,
  );
  return { store, source };
}

const pointer = (element: Element, type: "pointerdown" | "pointermove" | "pointerup" | "pointercancel", x: number, y: number): void => {
  act(() => {
    element.dispatchEvent(new MouseEvent(type, { clientX: x, clientY: y, bubbles: true, cancelable: true }));
  });
};
const placed = (store: ArchiveStore) => store.getSnapshot().playground.placements;
const place = async (title = /^Sample figure [0-9.]+ m/u) => fireEvent.click(await screen.findByRole("button", { name: title }, { timeout: 30000 }));

describe("playground workspace", () => {
  it("uses the keyboard quick formats menu without changing detailed export choices", async () => {
    const user = userEvent.setup();
    const { source } = await setup("#/playground/plan");
    await place();
    await waitFor(() => expect(source.getSnapshot().rows[0]?.status).toBe("ready"));
    fireEvent.click(screen.getByText("Export with options", { selector: "summary" }));
    const detailed = screen.getByLabelText<HTMLSelectElement>("Format");
    fireEvent.change(detailed, { target: { value: "dxf" } });
    const trigger = screen.getByRole("button", { name: "Quick export formats" });
    trigger.focus();
    await user.keyboard("{ArrowDown}");
    const menu = screen.getByRole("menu", { name: "Quick export formats" });
    expect(menu.contains(document.activeElement)).toBe(true);
    await user.keyboard("{Escape}");
    expect(document.activeElement).toBe(trigger);

    const blobs: Blob[] = [];
    vi.stubGlobal("URL", class extends URL {
      static createObjectURL(blob: Blob) { blobs.push(blob); return "blob:staffage-export"; }
      static revokeObjectURL() {}
    });
    vi.stubGlobal("Worker", class {
      onmessage?: (event: { data: { type: "done"; bytes: ArrayBufferLike } }) => void;
      postMessage({ page, parts }: Awaited<ReturnType<typeof prepareCompositionPdf>>) {
        const bytes = writePdfComposition(page, parts);
        queueMicrotask(() => this.onmessage?.({ data: { type: "done", bytes: bytes.buffer } }));
      }
      terminate() {}
    });
    const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    try {
      await user.click(trigger);
      await user.click(screen.getByRole("menuitem", { name: "PDF" }));
      await waitFor(() => expect(click).toHaveBeenCalledOnce());
      expect(blobs[0]?.type).toBe("application/pdf");
      expect(detailed.value).toBe("dxf");
    } finally {
      if (blobs.length) await new Promise(resolve => setTimeout(resolve, 1000));
      vi.unstubAllGlobals();
    }
  });

  it("explains why quick CAD is unavailable in the thermal field", async () => {
    const { store, source } = await setup("#/playground/plan");
    await place();
    await waitFor(() => expect(source.getSnapshot().rows[0]?.status).toBe("ready"));
    act(() => store.dispatch({ type: "playground-configured", patch: { view: "thermal" } }));
    fireEvent.click(screen.getByRole("button", { name: "Quick export formats" }));
    for (const format of ["DXF", "DWG"]) {
      const option = screen.getByRole("menuitem", { name: format });
      expect(option.getAttribute("aria-disabled")).toBe("true");
      expect(option.textContent).toContain("cannot preserve the thermal colour field");
      fireEvent.click(option);
      expect(screen.queryByRole("menu")).not.toBeNull();
    }
  });

  it("reports an unavailable quick DWG encoder without downloading", async () => {
    const { source } = await setup("#/playground/plan", "de");
    const id = sampleFigure.title.de;
    await place(new RegExp(`^${id} [0-9.,]+ m`, "u"));
    await waitFor(() => expect(source.getSnapshot().rows[0]?.status).toBe("ready"));
    const save = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(() => {});
    vi.stubGlobal("Worker", class {
      onmessage?: (event: { data: { type: "unavailable"; missing: string; reason: { en: string; de: string } } }) => void;
      postMessage() {
        queueMicrotask(() => this.onmessage?.({ data: { type: "unavailable", missing: "WASM", reason: { en: "Encoder offline", de: "Encoder nicht erreichbar" } } }));
      }
      terminate() {}
    });
    try {
      fireEvent.click(screen.getByRole("button", { name: "Formate für den Schnellexport" }));
      fireEvent.click(screen.getByRole("menuitem", { name: "DWG" }));
      await screen.findByText(/Encoder nicht erreichbar/);
      expect(save).not.toHaveBeenCalled();
    } finally { vi.unstubAllGlobals(); }
  });

  it("requests only intersecting palette previews and cancels previews leaving the viewport", async () => {
    const another = { ...sampleFigure, id: "another-figure", title: { en: "Another figure", de: "Andere Figur" } };
    const source = new CatalogStore({
      manifest: async () => ({ ...manifest, entries: [entryOf(sampleFigure), entryOf(another)] }) as unknown as Manifest,
      category: async () => ({ assets: [], revisions: {} }),
    });
    const preview = vi.spyOn(source, "loadPreview").mockResolvedValue(undefined);
    const listeners = new Map<Element, IntersectionObserverCallback>();
    vi.stubGlobal("IntersectionObserver", class {
      constructor(callback: IntersectionObserverCallback) { this.observe = (target) => { listeners.set(target, callback); }; }
      readonly observe: (target: Element) => void;
      disconnect() { listeners.clear(); }
    });
    try {
      await setup("#/playground/plan", "en", source);
      expect(preview).not.toHaveBeenCalled();
      const palette = screen.getByRole("region", { name: "Assets" });
      const observe = (title: RegExp, isIntersecting: boolean) => {
        const row = within(palette).getByRole("button", { name: title }).closest("li")!;
        const bounds = row.getBoundingClientRect();
        const entry = { target: row, isIntersecting, boundingClientRect: bounds, intersectionRatio: Number(isIntersecting), intersectionRect: isIntersecting ? bounds : new DOMRect(), rootBounds: bounds, time: performance.now() };
        act(() => listeners.get(row)!([entry], {} as IntersectionObserver));
      };
      observe(/^Sample figure/u, true);
      expect(preview.mock.calls.map(([entry]) => entry.id)).toEqual([sampleFigure.id]);
      observe(/^Sample figure/u, false);
      expect(preview.mock.calls[0]![1].aborted).toBe(true);
      observe(/^Another figure/u, true);
      expect(preview.mock.calls.map(([entry]) => entry.id)).toEqual([sampleFigure.id, another.id]);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it("draws and exports the selected plan rendition without loading the other styles", async () => {
    const root = resolve(import.meta.dirname, "../../../../🗂️catalog");
    const read = <T,>(file: string): T => JSON.parse(readFileSync(resolve(root, file), "utf8")) as T;
    const asset = read<{ asset: Asset }>("👤️humans/walking-commuter/🔣️.json").asset;
    const rendition = read<RenditionDocument>("👤️humans/walking-commuter/🎭️styles/goofy/🔣️.json");
    const style = read<StyleDocument>("🎭️styles/goofy/🔣️.json").style;
    if (style.rendition !== "file") throw new Error("Goofy must be an authored rendition style");
    const loadRendition = vi.fn<NonNullable<CatalogSource["rendition"]>>(async () => rendition);
    const source = new CatalogStore({
      manifest: async () => ({ ...manifest, entries: [{ ...entryOf(asset), styles: ["realistic", "goofy", "retro"] }] }) as Manifest,
      category: async () => ({ assets: [asset], revisions: {} }),
      asset: async () => ({ asset }),
      styles: async () => [style],
      rendition: loadRendition,
    }, () => []);
    const { store } = await setup("#/playground/plan", "en", source);
    await place(/^Walking Commuter [0-9.]+ m/u);
    const figure = await waitFor(() => {
      const element = document.querySelector<HTMLElement>('[data-stage="plan"] [data-placed="walking-commuter"]')!;
      expect(element.dataset.placedStyle).toBe("realistic");
      return element;
    });
    const realistic = figure.innerHTML;
    fireEvent.click(screen.getByText("Scene settings"));
    fireEvent.click(screen.getByRole("radio", { name: "Goofy" }));
    await waitFor(() => expect(figure.dataset.placedStyle).toBe("goofy"));
    expect(figure.innerHTML).not.toBe(realistic);
    expect(loadRendition.mock.calls.map((call) => call[2])).toEqual(["goofy"]);
    const playground = store.getSnapshot().playground;
    const job = { ...playground, assets: new Map([[asset.id, asset]]), viewpoint: "plan" as const, language: "en" as const, timeS: 0, timelineS: 5, title: "Plan", stylings: new Map([[asset.id, { style, rendition: rendition.rendition }]]) };
    const styledSvg = await exportComposition(job);
    const realistSvg = await exportComposition({ ...job, style: "realistic" });
    expect(styledSvg).not.toBe(realistSvg);
    expect(new DOMParser().parseFromString(styledSvg, "image/svg+xml").querySelector("parsererror")).toBeNull();
    const styledPdf = await prepareCompositionPdf(job);
    const realisticPdf = await prepareCompositionPdf({ ...job, style: "realistic" });
    expect(writePdfComposition(styledPdf.page, styledPdf.parts)).not.toEqual(writePdfComposition(realisticPdf.page, realisticPdf.parts));
  });
  it.each(["#/playground", "#/playground/plan", "#/playground/3d"])("filters houses and places one on %s", async (hash) => {
    const house = { ...sampleFigure, id: "sample-house", category: "houses", title: { en: "Sample house", de: "Musterhaus" }, dimensions: { ...sampleFigure.dimensions, widthM: 8, depthM: 8 } } as Asset;
    const houseEntry = { ...entryOf(house), category: "houses" };
    const houseManifest = { ...manifest, categories: [...manifest.categories, { id: "houses", emoji: "", title: { en: "Houses", de: "Häuser" }, description: { en: "", de: "" }, folder: "houses" }], entries: [entryOf(sampleFigure), houseEntry] } as Manifest;
    const source = new CatalogStore({ manifest: async () => houseManifest, category: async (category) => ({ assets: category.id === "houses" ? [house] : [sampleFigure], revisions: {} }), asset: async (_category, id) => ({ asset: id === house.id ? house : sampleFigure }) }, () => []);
    const { store } = await setup(hash, "en", source);
    fireEvent.change(screen.getByLabelText("Category"), { target: { value: "houses" } });
    expect(screen.queryByRole("button", { name: /^Sample figure [0-9.]+ m/u })).toBeNull();
    await waitFor(() => expect(source.getSnapshot().rows.find((row) => row.entry.id === house.id)?.status).toBe("ready"));
    await place(/^Sample house [0-9.]+ m/u);
    expect(placed(store).map((placement) => placement.asset)).toEqual([house.id]);
    expect(placed(store)[0]!.xM).toBeGreaterThanOrEqual(4);
    expect(store.getSnapshot().playground.lengthM).toBeGreaterThanOrEqual(placed(store)[0]!.xM + 4);
    const download = screen.getByRole("button", { name: "Quick export SVG" }) as HTMLButtonElement;
    expect(download.closest("header")).toBeTruthy();
    expect(download.disabled).toBe(hash.endsWith("/3d"));
  });

  it.each(["#/playground", "#/playground/plan"])("fits a house with a basement and sloping terrain on %s", async (hash) => {
    const house = (JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🗂️catalog/🏠️houses/slope-cantilever-house/🔣️.json"), "utf8")) as { asset: Asset }).asset;
    const source = new CatalogStore({
      manifest: async () => ({ ...manifest, categories: [{ id: "houses", emoji: "", title: { en: "Houses", de: "Häuser" }, description: { en: "", de: "" }, folder: "houses" }], entries: [{ ...entryOf(house), category: "houses" }] }) as Manifest,
      category: async () => ({ assets: [house], revisions: {} }),
      asset: async () => ({ asset: house }),
    }, () => []);
    const { store } = await setup(hash, "en", source);
    await waitFor(() => expect(source.getSnapshot().rows.find((row) => row.entry.id === house.id)?.status).toBe("ready"), { timeout: 30000 });
    await place(new RegExp(`^${house.title.en} [0-9.]+ m`, "u"));
    const figure = await waitFor(() => {
      const element = document.querySelector<HTMLElement>(`[data-stage] [role="group"] [data-placed="${house.id}"]`)!;
      expect(parseFloat(element.style.width)).toBeGreaterThan(0);
      return element;
    }, { timeout: 30000 });
    const ground = figure.closest<HTMLElement>("[data-near]")!;
    const stage = figure.closest<HTMLElement>('[role="group"]')!;
    const px = (element: HTMLElement, side: "left" | "top" | "width" | "height"): number => parseFloat(element.style[side]);
    const left = px(ground, "left") + px(figure, "left");
    const top = px(ground, "top") + px(figure, "top");
    expect(left).toBeGreaterThanOrEqual(0);
    expect(top).toBeGreaterThanOrEqual(0);
    expect(left + px(figure, "width")).toBeLessThanOrEqual(px(stage, "width"));
    expect(top + px(figure, "height")).toBeLessThanOrEqual(px(stage, "height"));
    if (!hash.endsWith("/plan")) expect(top + px(figure, "height")).toBeGreaterThan(px(ground, "top"));
    expect(store.getSnapshot().playground.lengthM).toBeGreaterThanOrEqual(placed(store)[0]!.xM);
  }, 90000);

  it("shows the measured ground before the first figure is placed", async () => {
    await setup();
    const stage = document.querySelector('[data-stage="section"]')!;
    expect(within(stage as HTMLElement).getByText("Nothing placed yet")).toBeTruthy();
    expect(stage.querySelector("[data-metre-px]")?.textContent).toContain("5 m");
  });

  it("fits the full drawing after viewing it at print size", async () => {
    const { store } = await setup("#/playground/plan");
    act(() => store.dispatch({ type: "playground-configured", patch: { lengthM: 200, depthM: 2, scale: 1 } }));
    const stage = screen.getByRole("region", { name: "Floor plan" });
    expect(stage.parentElement?.hasAttribute("data-staffage-scroll-parent")).toBe(true);
    const drawing = within(stage).getByRole("group", { name: /floor plan/i });
    fireEvent.click(screen.getByText("Scene settings", { selector: "summary" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "100 % = print size" }));
    expect(parseFloat(drawing.style.width)).toBeGreaterThan(1000);
    fireEvent.click(screen.getByRole("button", { name: "Fit to width" }));
    expect(parseFloat(drawing.style.width)).toBeLessThanOrEqual(1000);
  });


  it("zooms the floor plan with the wheel and controls", async () => {
    await setup("#/playground/plan");
    const stage = screen.getByRole("region", { name: "Floor plan" });
    const drawing = within(stage).getByRole("group", { name: /floor plan/i });
    const initial = parseFloat(drawing.style.width);
    stage.scrollLeft = 100;
    stage.scrollTop = 100;
    fireEvent.wheel(stage, { deltaY: -120, clientX: 100, clientY: 100 });
    expect(parseFloat(drawing.style.width)).toBeGreaterThan(initial);
    expect(stage.scrollLeft).toBeGreaterThan(100);
    expect(stage.scrollTop).toBeGreaterThan(100);
    const left = stage.scrollLeft;
    pointer(stage, "pointerdown", 100, 100);
    pointer(stage, "pointermove", 80, 100);
    pointer(stage, "pointerup", 80, 100);
    expect(stage.scrollLeft).toBe(left + 20);
    const touch = (type: string, id: number, x: number) => {
      const event = new MouseEvent(type, { bubbles: true, clientX: x, clientY: 100 });
      Object.defineProperties(event, { pointerId: { value: id }, pointerType: { value: "touch" } });
      act(() => stage.dispatchEvent(event));
    };
    const beforePinch = parseFloat(drawing.style.width);
    touch("pointerdown", 1, 100);
    touch("pointerdown", 2, 200);
    touch("pointermove", 2, 250);
    touch("pointerup", 1, 100);
    touch("pointerup", 2, 250);
    expect(parseFloat(drawing.style.width)).toBeGreaterThan(beforePinch);
    fireEvent.click(screen.getByText("Scene settings", { selector: "summary" }));
    const larger = parseFloat(drawing.style.width);
    fireEvent.click(screen.getByRole("button", { name: "Zoom out" }));
    expect(parseFloat(drawing.style.width)).toBeLessThan(larger);
  });

  it("keeps the shortcut reference folded until requested", async () => {
    await setup();
    const summary = screen.getByText("Keyboard shortcuts", { selector: "summary" });
    const disclosure = summary.closest("details")!;
    expect(disclosure.open).toBe(false);
    fireEvent.click(summary);
    expect(disclosure.open).toBe(true);
    expect(disclosure.textContent).toContain("Page Down");
  });

  it("resumes a cancelled catalog load from the picker", async () => {
    const category = vi.fn<CatalogSource["category"]>()
      .mockImplementationOnce(async (_entry, signal) => {
        await new Promise<void>(resolve => signal?.addEventListener("abort", () => resolve(), { once: true }));
        return null;
      })
      .mockResolvedValue({ assets: [sampleFigure], revisions: {} });
    const source = new CatalogStore({ manifest: async () => manifest, category }, () => []);
    const { store } = await setup("#/playground", "en", source);
    await waitFor(() => expect(category).toHaveBeenCalledTimes(1));
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    fireEvent.click(await screen.findByRole("button", { name: translator("en")("action.retry") }));
    await place();
    expect(placed(store)).toHaveLength(1);
  });

  it("loads only the visible palette page and placed assets", async () => {
    const assets = Array.from({ length: 65 }, (_, index) => ({
      ...sampleFigure, id: `figure-${index + 1}`, title: { en: `Figure ${index + 1}`, de: `Figur ${index + 1}` },
    }));
    const category = vi.fn<CatalogSource["category"]>();
    const asset = vi.fn<NonNullable<CatalogSource["asset"]>>().mockResolvedValue(null);
    const source = new CatalogStore({ manifest: async () => ({ ...manifest, entries: assets.map(entryOf) } as unknown as Manifest), category, asset }, () => []);
    await setup("#/playground/plan", "en", source);
    expect(screen.getByRole("button", { name: /^Figure 1 [0-9.]+ m/u }).getAttribute("title")).toBe("Place Figure 1 on the ground line");
    await waitFor(() => expect(asset).toHaveBeenCalledTimes(24));
    expect(category).not.toHaveBeenCalled();
    expect(asset.mock.calls.map((call) => call[1])).not.toContain("figure-25");
    fireEvent.click(screen.getByRole("button", { name: /next page/i }));
    await waitFor(() => expect(asset.mock.calls.map((call) => call[1])).toContain("figure-25"));
    expect(category).not.toHaveBeenCalled();
  });

  it("can place the last asset of a catalog with more than sixty entries", async () => {
    const assets = Array.from({ length: 65 }, (_, index) => ({
      ...sampleFigure, id: `figure-${index + 1}`, title: { en: `Figure ${index + 1}`, de: `Figur ${index + 1}` },
    }));
    const source = new CatalogStore({
      manifest: async () => ({ ...manifest, entries: assets.map(entryOf) } as unknown as Manifest),
      category: async () => ({ assets, revisions: {} }),
    }, () => []);
    await source.loadManifest();
    await source.loadCategory("humans");
    const { store } = await setup("#/playground", "en", source);
    const picker = within(screen.getByRole("complementary", { name: "Assets" }));
    const seen = new Set<string>();
    for (let page = 0; page < assets.length; page++) {
      for (const button of picker.queryAllByRole("button", { name: /^Figure / })) seen.add(button.getAttribute("title")!);
      const next = picker.queryByRole("button", { name: /next/i });
      if (!next || next.hasAttribute("disabled")) break;
      fireEvent.click(next);
    }
    expect(seen.size).toBe(assets.length);
    fireEvent.click(picker.getAllByRole("button", { name: /^Figure / }).at(-1)!);
    expect(placed(store)).toHaveLength(1);
  });
});

describe("🧭️ the tabs", () => {
  it("offers the section, the floor plan and the 3D playground at their own addresses and keeps the scene when switching", async () => {
    const { store } = await setup();
    const links = within(screen.getByRole("navigation", { name: "Playgrounds" })).getAllByRole("link");
    expect(links.map((link) => [link.textContent, link.getAttribute("href"), link.getAttribute("aria-current")])).toEqual([["Section", "#/playground", "page"], ["Floor plan", "#/playground/plan", null], ["3D", "#/playground/3d", null]]);
    await place();
    const id = placed(store)[0]!.id;
    expect(document.querySelector("[data-stage]")!.getAttribute("data-stage")).toBe("section");
    window.location.hash = "#/playground/plan";
    await waitFor(() => expect(document.querySelector("[data-stage='plan']")).not.toBeNull());
    expect(document.querySelector(`[data-placement="${id}"]`)).not.toBeNull();
    expect(document.querySelector("[data-viewpoint='plan'][role='group']")!.getAttribute("aria-label")).toMatch(/Floor plan with 1 placed figures at scale 1:100/u);
    expect(screen.getByRole("link", { name: "Floor plan" }).getAttribute("aria-current")).toBe("page");
    window.location.hash = "#/playground";
    await waitFor(() => expect(document.querySelector("[data-stage='section']")).not.toBeNull());
    expect(placed(store).map((placement) => placement.id)).toEqual([id]);
  });

  it("chooses between the side and the front elevation in the section only", async () => {
    const { store } = await setup();
    fireEvent.click(screen.getByText("Scene settings", { selector: "summary" }));
    const group = await screen.findByRole("radiogroup", { name: "Viewpoint" });
    expect(within(group).getAllByRole("radio").map((radio) => radio.getAttribute("aria-label"))).toEqual(["Side elevation", "Front elevation"]);
    fireEvent.click(within(group).getByRole("radio", { name: "Front elevation" }));
    expect(store.getSnapshot().playground.viewpoint).toBe("front");
    window.location.hash = "#/playground/plan";
    await waitFor(() => expect(document.querySelector("[data-stage='plan']")).not.toBeNull());
    expect(screen.queryByRole("radiogroup", { name: "Viewpoint" })).toBeNull();
    expect(document.querySelector("[data-viewpoint='plan']")).not.toBeNull();
  });

  it("drags a figure in both directions in the plan, up being the asset's left", async () => {
    const { store } = await setup("#/playground/plan");
    await place();
    const before = placed(store)[0]!;
    const metrePx = Number(document.querySelector("[data-metre-px]")!.getAttribute("data-metre-px"));
    const hit = document.querySelector<HTMLElement>(`[data-placement="${before.id}"]`)!;
    pointer(hit, "pointerdown", 100, 100);
    pointer(hit, "pointermove", 100 + metrePx, 100 - metrePx / 2);
    pointer(hit, "pointerup", 100 + metrePx, 100 - metrePx / 2);
    const after = placed(store)[0]!;
    expect(after.xM).toBeCloseTo(before.xM + 1, 6);
    expect(after.zM).toBeCloseTo(0.5, 6);
    await waitFor(() => expect(document.querySelector("[aria-live=polite]")!.textContent).toMatch(/Dropped Sample figure at x .* m, z .* m/u));
  });

  it("selects a placed figure with Enter, Space or a click without selecting it on focus", async () => {
    const user = userEvent.setup();
    const { store } = await setup();
    await place();
    await place();
    const [first, second] = placed(store).map(({ id }) => document.querySelector<HTMLElement>(`[data-placement="${id}"]`)!);
    const selected = () => [first!, second!].map((figure) => figure.getAttribute("aria-pressed"));

    act(() => first!.focus());
    expect(selected()).toEqual(["false", "true"]);
    await user.keyboard("{Enter}");
    expect(selected()).toEqual(["true", "false"]);
    act(() => second!.focus());
    await user.keyboard(" ");
    expect(selected()).toEqual(["false", "true"]);
    fireEvent.click(first!);
    expect(selected()).toEqual(["true", "false"]);
  });

  it("returns a figure to its original position when the pointer gesture is cancelled", async () => {
    const { store } = await setup("#/playground/plan");
    await place();
    const before = placed(store)[0]!;
    const hit = document.querySelector<HTMLElement>(`[data-placement="${before.id}"]`)!;
    pointer(hit, "pointerdown", 100, 100);
    pointer(hit, "pointermove", 125, 90);
    expect(Number(hit.dataset.xM)).not.toBe(before.xM);
    pointer(hit, "pointercancel", 125, 90);
    expect(placed(store)[0]).toEqual(before);
    expect(Number(hit.dataset.xM)).toBe(before.xM);
  });
});

describe("🎛️ playback of one figure and of the timeline", () => {
  it("pauses, scrubs, loops, speeds up and moves one figure without touching the others", async () => {
    const { store } = await setup();
    await place();
    await place();
    const [first, second] = placed(store);
    fireEvent.click(document.querySelector<HTMLElement>(`[data-placement="${first!.id}"]`)!);
    const panel = await waitFor(() => {
      const found = document.querySelector<HTMLElement>(`[data-asset-panel="${first!.id}"]`);
      expect(found).not.toBeNull();
      return within(found!);
    });
    fireEvent.click(panel.getByRole("button", { name: "Pause Sample figure" }));
    expect(placed(store)[0]!.holdS).not.toBeNull();
    expect(placed(store)[1]!.holdS).toBeNull();
    fireEvent.change(panel.getByRole("slider", { name: "Clip time" }), { target: { value: "0.5" } });
    expect(placed(store)[0]!.holdS).toBeCloseTo(0.5, 6);
    fireEvent.click(panel.getByRole("button", { name: "Play Sample figure" }));
    expect(placed(store)[0]!.holdS).toBeNull();
    fireEvent.click(panel.getByRole("checkbox", { name: "Loop" }));
    expect(placed(store)[0]!.loop).toBe(false);
    fireEvent.change(panel.getByRole("combobox", { name: "Speed" }), { target: { value: "2" } });
    expect(placed(store)[0]!.speed).toBe(2);
    fireEvent.change(panel.getByRole("combobox", { name: "Pose or clip" }), { target: { value: "clip:idle-breathing" } });
    expect(placed(store)[0]!.pick).toEqual({ kind: "clip", clip: "idle-breathing" });
    expect(placed(store)[1]).toMatchObject({ pick: null, speed: 1, loop: true, id: second!.id });
  });

  it("moves and resizes a window on the timeline by keyboard, with the stated steps, and announces it", async () => {
    const { store } = await setup();
    await place();
    const id = placed(store)[0]!.id;
    const bar = await waitFor(() => {
      const found = document.querySelector<HTMLElement>(`[data-bar="${id}"]`);
      expect(found).not.toBeNull();
      return found!;
    });
    expect(bar.getAttribute("role")).toBe("slider");
    expect(bar.getAttribute("aria-label")).toBe("Start of Sample figure on the timeline");
    fireEvent.keyDown(bar, { key: "ArrowRight" });
    expect(placed(store)[0]!.startS).toBeCloseTo(0.1, 6);
    fireEvent.keyDown(document.querySelector(`[data-bar="${id}"]`)!, { key: "ArrowRight", shiftKey: true });
    expect(placed(store)[0]!.startS).toBeCloseTo(1.1, 6);
    fireEvent.keyDown(document.querySelector(`[data-bar="${id}"]`)!, { key: "Home" });
    expect(placed(store)[0]!.startS).toBe(0);
    const end = document.querySelector<HTMLElement>(`[data-bar-end="${id}"]`)!;
    fireEvent.keyDown(end, { key: "ArrowLeft", shiftKey: true });
    expect(placed(store)[0]!.durationS).not.toBeNull();
    const length = placed(store)[0]!.durationS!;
    fireEvent.keyDown(document.querySelector(`[data-bar-end="${id}"]`)!, { key: "ArrowRight", altKey: true });
    expect(placed(store)[0]!.durationS).toBeCloseTo(length + 0.01, 6);
    fireEvent.keyDown(document.querySelector(`[data-bar-end="${id}"]`)!, { key: "End" });
    expect(placed(store)[0]!.durationS).toBeNull();
    await waitFor(() => expect(document.querySelector("[aria-live=polite]")!.textContent).toMatch(/plays until the end of the timeline/u));
  });

  it("has one transport for the whole timeline and a length that follows the longest window unless set", async () => {
    const { store } = await setup();
    await place();
    const timeline = within(screen.getByRole("region", { name: "Timeline" }));
    expect(timeline.getByRole("group", { name: "Timeline playback" })).toBeTruthy();
    expect(timeline.getByRole("button", { name: "Play" })).toBeTruthy();
    fireEvent.click(timeline.getByRole("checkbox", { name: "Length follows the longest window" }));
    expect(store.getSnapshot().playground.timelineS).not.toBeNull();
    fireEvent.click(timeline.getByRole("checkbox", { name: "Length follows the longest window" }));
    expect(store.getSnapshot().playground.timelineS).toBeNull();
  });
});

describe("🔄️ a catalog that changes under the page", () => {
  it("offers the clips of the current revision and names a pick the new revision no longer has", async () => {
    const { store, source } = await setup();
    await place();
    store.dispatch({ type: "placement-changed", id: placed(store)[0]!.id, patch: { pick: { kind: "clip", clip: "bag-swing" } } });
    fireEvent.click(document.querySelector<HTMLElement>(`[data-placement="${placed(store)[0]!.id}"]`)!);
    const panel = await waitFor(() => {
      const found = document.querySelector<HTMLElement>("[data-asset-panel]");
      expect(found).not.toBeNull();
      return within(found!);
    });
    await waitFor(() => expect(panel.getByRole("combobox", { name: "Pose or clip" }).textContent).toContain("Clip: "));
    expect(panel.getAllByRole("option").some((option) => option.getAttribute("value") === "clip:bag-swing")).toBe(true);
    current = { ...sampleFigure, clips: sampleFigure.clips.filter((clip) => clip.id !== "bag-swing") };
    await source.retryCategory("humans");
    await waitFor(() => expect(within(document.querySelector<HTMLElement>("[data-asset-panel]")!).getAllByRole("option").some((option) => option.getAttribute("value") === "clip:bag-swing")).toBe(false));
    expect(document.querySelector("[data-asset-panel]")!.textContent).toContain('no longer has "bag-swing"');
    expect(placed(store)[0]!.pick).toEqual({ kind: "clip", clip: "bag-swing" });
  });
});

describe("🧊️ the 3D playground", () => {
  it("prepares the placed figures into one scene with progress and shows it", async () => {
    const { store } = await setup("#/playground/3d");
    await place();
    await place();
    store.dispatch({ type: "playground-configured", patch: { camera: "plan" } });
    const stage = await waitFor(() => {
      const found = document.querySelector<HTMLElement>("[data-model-playground]");
      expect(found).not.toBeNull();
      return found!;
    }, { timeout: 30000 });
    await waitFor(() => expect(stage.getAttribute("data-state")).toBe("ready"), { timeout: 120000 });
    expect(stage.getAttribute("data-parts")).toBe("2");
    expect(stage.querySelector("canvas")).not.toBeNull();
    expect(within(stage).getAllByRole("button").filter((button) => button.hasAttribute("data-preset")).map((button) => button.getAttribute("data-preset"))).toEqual(["elevation", "front", "plan", "axonometric", "perspective"]);
    expect(within(stage).getByRole("button", { name: "Plan (top view)" }).getAttribute("aria-pressed")).toBe("true");
    fireEvent.change(within(stage).getByLabelText("Format"), { target: { value: "png" } });
    expect(within(stage).getByRole("option", { name: "3D viewport PNG" }).getAttribute("value")).toBe("png");
    expect(within(stage).queryByLabelText("Curved geometry quality")).toBeNull();
    expect(within(stage).queryByLabelText("Sampling rate")).toBeNull();
    expect(within(stage).getByText(/current 3D camera, playhead and visible flow/u)).toBeTruthy();
  }, 180000);

  it("names the assets that have no model at the chosen scale instead of drawing another scale", async () => {
    const { store } = await setup("#/playground/3d");
    await place();
    store.dispatch({ type: "playground-configured", patch: { scale: 75 } });
    const stage = await waitFor(() => {
      const found = document.querySelector<HTMLElement>("[data-model-playground]");
      expect(found).not.toBeNull();
      return found!;
    }, { timeout: 30000 });
    await waitFor(() => expect(stage.textContent).toContain("No 3D model at 1:75: 1"));
    expect(stage.getAttribute("data-parts")).toBe("0");
  });

  it("can be cancelled while it prepares and tried again", async () => {
    current = { ...sampleFigure };
    const { store } = await setup("#/playground/3d");
    await place();
    const stage = await waitFor(() => {
      const found = document.querySelector<HTMLElement>("[data-model-playground]");
      expect(found).not.toBeNull();
      return found!;
    }, { timeout: 30000 });
    const cancel = await within(stage).findByRole("button", { name: "Cancel" }, { timeout: 30000 });
    fireEvent.click(cancel);
    await waitFor(() => expect(stage.getAttribute("data-state")).toBe("cancelled"));
    expect(placed(store)).toHaveLength(1);
    fireEvent.click(within(stage).getByRole("button", { name: "Try again" }));
    await waitFor(() => expect(stage.getAttribute("data-state")).toBe("ready"), { timeout: 120000 });
  }, 180000);
});

describe("🌍️ both languages", () => {
  it("names the tabs, the timeline and the controls in German", async () => {
    await setup("#/playground", "de");
    expect(within(screen.getByRole("navigation", { name: "Spielplätze" })).getAllByRole("link").map((link) => link.textContent)).toEqual(["Schnitt", "Grundriss", "3D"]);
    expect(screen.getByRole("region", { name: "Zeitleiste" })).toBeTruthy();
  });
});

describe("🧭️ yaw and mirror in the floor plan", () => {
  it("turns a figure about its ground point, positive yaw to the left, and flips a mirrored one across its forward axis", async () => {
    const { store } = await setup("#/playground/plan");
    await place();
    const id = placed(store)[0]!.id;
    const turn = () => document.querySelector<HTMLElement>("[data-plan-turn]")!;
    await waitFor(() => expect(turn()?.style.transform).toBe("rotate(0deg)"));
    act(() => store.dispatch({ type: "placement-changed", id, patch: { yawDeg: 90, mirrored: true } }));
    await waitFor(() => expect(turn().getAttribute("data-yaw-deg")).toBe("90"));
    expect(turn().style.transform).toBe("rotate(-90deg) scaleY(-1)");
    expect(turn().getAttribute("data-flipped")).toBe("true");
    expect(screen.queryByText(/mirrored placements are drawn unmirrored here/u)).toBeNull();
  });
});
