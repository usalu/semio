/** 🎭️ The styled 3D model of the archive app: when the model viewpoints are offered, what the viewer says, how the model request, the playground and the downloads carry the style, and one real handcrafted model built and exported with the Khronos validator and three.js as oracles.
 * @see ./🥒️.feature — the scenarios */
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { STYLE_IDS } from "@teaching/staffage";
import type { Manifest, Style } from "@teaching/staffage";
import { exportFigure } from "@teaching/staffage-react";
import { loadGlb, validateGlb } from "../../../../🧪️tests/🧰️support/🧊️.ts";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ENGLISH } from "../../🔨️modules/🌐️i18n/🔠️english/🟦️.ts";
import { GERMAN } from "../../🔨️modules/🌐️i18n/🔡️german/🟦️.ts";
import { CatalogStore, bundledCatalog, type CategoryDocument } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { Viewer } from "../../🔨️modules/🎛️viewer/🟦️.tsx";
import { stylingOf, styleReason, styleUnavailable, volumeScalesOf, type RenditionFile, type RenditionState } from "../../🔨️modules/🎭️styles/🟦️.ts";
import { ArchiveStore, INITIAL_STATE, STORAGE_VERSION, memoryStorage, reduce, sanitize } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { DEFAULT_VIEWER, addressProblems, playgroundFromParams, playgroundToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { analyticOptionsOf, modelOptionsOf, prepareModel } from "../../🔨️modules/🧊️spatial/🏭️prepare/🟦️.ts";
import { modelKey, type SpatialRequest } from "../../🔨️modules/🧊️spatial/🟦️.ts";
import { spatialFilename } from "../../🔨️modules/📤️downloads/🟦️.ts";
import { sampleFigure, walker } from "../🧰️support/🧰️.ts";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const withVolumes = (scales: readonly string[]): RenditionFile => ({ rendition: { asset: walker.id, style: "goofy", representations: { "50": { denominator: 50, validRange: { minDenominator: 20, maxDenominator: 75 } } }, volumes: Object.fromEntries(scales.map((scale) => [scale, { status: "authored", denominator: Number(scale), body: [] }])) } }) as unknown as RenditionFile;
const multi = (scales: readonly string[]): RenditionFile => ({ rendition: { asset: walker.id, style: "goofy", representations: Object.fromEntries(scales.map((scale) => [scale, { denominator: Number(scale), validRange: { 50: { minDenominator: 20, maxDenominator: 75 }, 100: { minDenominator: 75, maxDenominator: 150 }, 200: { minDenominator: 150, maxDenominator: 350 }, 500: { minDenominator: 350, maxDenominator: 1000 } }[scale as "50"] }])), volumes: Object.fromEntries(scales.map((scale) => [scale, { status: "authored", denominator: Number(scale), body: [] }])) } }) as unknown as RenditionFile;
const ready: RenditionState = { state: "ready", document: withVolumes(["50"]) };
const input = { style: "goofy", view: "dark-solid", scale: 50, listed: ["realistic", "goofy"], rendition: ready } as const;

describe("🧊️ the model viewpoints are made from volumes", () => {
  it("offers the 3D model and the axonometric drawing where the rendition has volumes", () => {
    expect(volumeScalesOf(ready.document!)).toEqual([50]);
    for (const viewpoint of ["model", "axonometric"]) expect(styleUnavailable({ ...input, viewpoint })).toBeNull();
  });

  it("offers a rendition at exactly the scales it has drawn and modelled, and names them otherwise", () => {
    const partial: RenditionState = { state: "ready", document: multi(["50", "200", "500"]) };
    const at = (scale: number, viewpoint: string) => styleUnavailable({ ...input, scale, viewpoint, rendition: partial });
    for (const scale of [50, 200, 500]) for (const viewpoint of ["elevation", "model", "axonometric"]) expect(at(scale, viewpoint)).toBeNull();
    for (const viewpoint of ["elevation", "front", "plan"]) expect(at(100, viewpoint)).toEqual({ why: "range", scales: [50, 200, 500] });
    expect(at(100, "model")).toEqual({ why: "volume", scales: [50, 200, 500] });
    for (const language of ["en", "de"] as const) expect(styleReason(translator(language), "Goofy", 100, at(100, "elevation")!)).toMatch(/1:50, 1:200, 1:500/u);
  });

  it("refuses a scale without volumes by name and keeps the planar viewpoints and the other reasons", () => {
    for (const viewpoint of ["model", "axonometric"]) expect(styleUnavailable({ ...input, viewpoint, scale: 60 })).toEqual({ why: "volume", scales: [50] });
    for (const viewpoint of ["elevation", "front", "plan"]) expect(styleUnavailable({ ...input, viewpoint, scale: 60 })).toBeNull();
    expect(styleUnavailable({ ...input, viewpoint: "model", scale: 100 })).toEqual({ why: "volume", scales: [50] });
    expect(styleUnavailable({ ...input, viewpoint: "elevation", scale: 100 })).toEqual({ why: "range", scales: [50] });
    expect(styleUnavailable({ ...input, viewpoint: "model", view: "thermal" })).toEqual({ why: "analytic" });
    expect(styleUnavailable({ ...input, viewpoint: "model", rendition: { state: "ready", document: withVolumes([]) } })).toEqual({ why: "volume", scales: [] });
    expect(styleUnavailable({ ...input, viewpoint: "model", scale: 60, rendition: { state: "loading" } })).toBeNull();
  });

  it.each(["en", "de"] as const)("names the scales that have volumes in %s", (language) => {
    const reason = styleReason(translator(language), "Goofy", 60, { why: "volume", scales: [50, 100] });
    expect(reason).toMatch(/1:50, 1:100/u);
    expect(reason).toMatch(/1:60/u);
    expect(reason).not.toMatch(/\{\w+\}/u);
  });

  it("has no text that says the model stays realistic", () => {
    expect(Object.keys(ENGLISH)).not.toContain("style.model");
    expect(Object.keys(GERMAN)).not.toContain("style.model");
    for (const text of [...Object.values(ENGLISH), ...Object.values(GERMAN)]) expect(text).not.toMatch(/3D model is shown realistic|3D-Modell wird realistisch gezeigt/u);
  });
});

describe("🎛️ the viewer at the 3D model viewpoint", () => {
  const manifest = {
    $schema: "",
    version: "semio.staffage/v2",
    categories: [{ id: "humans", emoji: "", title: { en: "Humans", de: "Menschen" }, description: { en: "h", de: "h" }, folder: "humans" }],
    collections: [],
    entries: [{ id: walker.id, category: "humans", title: walker.title, heightM: 1.7, widthM: 0.5, powerW: 0, poses: [], clips: [], representations: { "500": "unavailable", "200": "authored", "100": "authored", "50": "authored" }, symbols: [], styles: ["realistic", "goofy"], analytics: [], exports: [], distinction: walker.summary }],
  } as unknown as Manifest;
  const summary = { en: "Rubber hose.", de: "Gummischlauch." };
  const catalog = (): CatalogStore => new CatalogStore({
    manifest: async () => manifest,
    category: async () => ({ assets: [walker], revisions: {} }) satisfies CategoryDocument,
    styles: async () => STYLE_IDS.map((id) => ({ id, title: { en: id, de: id }, summary, rendition: id === "realistic" ? "asset" : "file" })) as unknown as readonly Style[],
    rendition: async () => ({ ...withVolumes(["50"]), rendition: { ...withVolumes(["50"]).rendition, representations: { "50": { denominator: 50, validRange: { minDenominator: 20, maxDenominator: 120 } } } } }) as RenditionFile,
  });

  async function show(patch: Partial<typeof DEFAULT_VIEWER>, language: "en" | "de" = "en"): Promise<void> {
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 160, bottom: 120, width: 160, height: 120, toJSON: () => ({}) });
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    const store = catalog();
    await store.loadManifest();
    await store.loadCategory("humans");
    render(
      <ArchiveProvider language={language} t={translator(language)} catalog={store} store={new ArchiveStore(memoryStorage(), ["dark-line"])}>
        <Viewer asset={walker} viewer={{ ...DEFAULT_VIEWER, viewpoint: "model", selection: { kind: "pose", pose: "stand" }, ...patch }} onChange={() => undefined} />
      </ArchiveProvider>,
    );
  }
  const radio = (name: string): HTMLElement => screen.getByRole("radio", { name });

  it("chooses goofy at 1:50 without a note about realism", async () => {
    await show({ style: "goofy", scale: 50 });
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-checked")).toBe("true"));
    expect(radio("Goofy").getAttribute("aria-disabled")).toBeNull();
    expect(document.body.textContent).not.toMatch(/stays realistic|shown realistic/u);
  });

  it("disables goofy at a scale without volumes and says which scales have them, for the axonometric drawing too", async () => {
    await show({ style: "goofy", scale: 60 });
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-disabled")).toBe("true"));
    expect(radio("Goofy").getAttribute("aria-description")).toMatch(/1:50, not for 1:60/u);
    expect(radio("Realistic").getAttribute("aria-checked")).toBe("true");
    cleanup();
    await show({ style: "goofy", scale: 60, viewpoint: "axonometric" });
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-disabled")).toBe("true"));
    cleanup();
    await show({ style: "goofy", scale: 60, viewpoint: "elevation" });
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-disabled")).toBeNull());
  });

  it("keeps the measured views disabled with their own reason, in German too", async () => {
    await show({ style: "goofy", scale: 50, view: "thermal" }, "de");
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-disabled")).toBe("true"));
    expect(radio("Goofy").getAttribute("aria-description")).toMatch(/Messansichten/u);
    expect(radio("Realistisch").getAttribute("aria-checked")).toBe("true");
  });
});

describe("🔑️ the model request carries the style", () => {
  const base: SpatialRequest = { view: "light-solid", style: "realistic", scale: 50, query: { kind: "pose", pose: "stand" }, language: "en" };
  const styling = { style: { id: "goofy" }, rendition: { asset: walker.id, style: "goofy" } } as unknown as NonNullable<SpatialRequest["styling"]>;

  it("makes another model for another style and the same one for the same style", () => {
    expect(modelKey(sampleFigure, { ...base, style: "goofy", styling })).not.toBe(modelKey(sampleFigure, base));
    expect(modelKey(sampleFigure, { ...base, style: "goofy", styling })).toBe(modelKey(sampleFigure, { ...base, style: "goofy", styling, view: "dark-line" }));
  });

  it("hands the style and its rendition to the library, realistic explicitly", () => {
    expect(analyticOptionsOf(base)).toMatchObject({ style: "realistic" });
    expect(analyticOptionsOf(base)).not.toHaveProperty("styling");
    expect(modelOptionsOf(sampleFigure, { ...base, style: "goofy", styling })).toMatchObject({ style: "goofy", styling, flowGeometry: false });
  });

  it("names the 3D downloads with the style unless it is realistic", () => {
    for (const format of ["glb", "fbx", "model", "model-zip"] as const) {
      const what = format === "fbx" || format === "model-zip" ? { clip: "walk" } : { pose: "stand" };
      const realistic = spatialFilename(sampleFigure, format, what, 50, "light-solid", "realistic");
      const styled = spatialFilename(sampleFigure, format, what, 50, "light-solid", "goofy");
      expect(styled).not.toBe(realistic);
      expect(styled).toContain("goofy");
      expect(realistic).not.toContain("realistic");
    }
  });
});

describe("🧪️ the playground carries the style", () => {
  it("starts realistic, writes only another style and reads it back", () => {
    expect(INITIAL_STATE.playground.style).toBe("realistic");
    expect(playgroundToParams(INITIAL_STATE.playground).has("st")).toBe(false);
    const retro = { ...INITIAL_STATE.playground, style: "retro" as const, scale: 50 };
    const params = playgroundToParams(retro);
    expect(params.get("st")).toBe("retro");
    expect(playgroundFromParams(new URLSearchParams(params.toString()))).toEqual(retro);
  });

  it("drops an unknown style from the address and from storage and says so", () => {
    expect(playgroundFromParams(new URLSearchParams("st=cubist&cam=front"))?.style).toBe("realistic");
    expect(addressProblems(new URLSearchParams("st=cubist"), "playground", "model").map((problem) => problem.en)).toEqual([expect.stringContaining("unknown style")]);
    expect(addressProblems(new URLSearchParams("st=retro"), "playground", "model")).toEqual([]);
    expect(sanitize({ version: STORAGE_VERSION, state: { playground: { style: "cubist" } } }, ["dark-line"]).playground.style).toBe("realistic");
    expect(sanitize({ version: STORAGE_VERSION, state: { playground: { style: "retro" } } }, ["dark-line"]).playground.style).toBe("retro");
  });

  it("configures the style as an event", () => {
    expect(reduce(INITIAL_STATE, { type: "playground-configured", patch: { style: "manga" } }).playground.style).toBe("manga");
  });
});

describe("📦️ a handcrafted model of the catalog", () => {
  it("is prepared and downloaded in its style, differs from the realistic one and validates", async () => {
    const manifest = await bundledCatalog.manifest();
    const entry = manifest.entries.find(({ id }) => id === "street-lamp")!;
    const category = manifest.categories.find(({ id }) => id === entry.category)!;
    const registry = await bundledCatalog.styles!();
    const file = await bundledCatalog.rendition!(category, "street-lamp", "aquarell");
    const loaded = (await bundledCatalog.asset!(category, "street-lamp"))!.asset;
    const styling = stylingOf(registry, "aquarell", { state: "ready", document: file! })!;
    expect(volumeScalesOf(file!)).toContain(50);
    const request: SpatialRequest = { view: "light-solid", style: "realistic", scale: 50, query: { kind: "pose", pose: loaded.presentation.defaultPose }, language: "en", scales: [50] };
    const realistic = await prepareModel(loaded, request);
    const styled = await prepareModel(loaded, { ...request, style: "aquarell", styling });
    expect(styled).not.toBe(realistic);
    expect(JSON.stringify(styled.meshes)).not.toBe(JSON.stringify(realistic.meshes));
    expect(await prepareModel(loaded, { ...request, style: "aquarell", styling })).toBe(styled);
    const made = await exportFigure(loaded, { kind: "pose", pose: loaded.presentation.defaultPose }, { view: "light-solid", style: "aquarell", styling, viewpoint: "elevation", scale: { denominator: 50 }, language: "en" }, "glb");
    if (made.status !== "done") throw new Error(`export ${made.status}`);
    expect(made.filename).toContain("aquarell");
    expect((await validateGlb(made.bytes)).errors).toBe(0);
    const three = await loadGlb(made.bytes);
    expect(three.parser.json.nodes.length).toBeGreaterThan(0);
    const plain = await exportFigure(loaded, { kind: "pose", pose: loaded.presentation.defaultPose }, { view: "light-solid", style: "realistic", viewpoint: "elevation", scale: { denominator: 50 }, language: "en" }, "glb");
    if (plain.status !== "done") throw new Error(`export ${plain.status}`);
    expect(Buffer.from(plain.bytes).equals(Buffer.from(made.bytes))).toBe(false);
  }, 120_000);
});
