/** 🎭️ The style dimension of the archive app: address round trips, the filter, the reasons a style is not offered, the viewer's control and the completeness of the texts.
 * @see ./🥒️.feature — the scenarios */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { STYLE_IDS, writeSvg } from "@teaching/staffage";
import type { Manifest, ManifestEntry, Style } from "@teaching/staffage";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ENGLISH } from "../../🔨️modules/🌐️i18n/🔠️english/🟦️.ts";
import { STYLE_EN } from "../../🔨️modules/🌐️i18n/🔠️english/🎭️style.ts";
import { GERMAN } from "../../🔨️modules/🌐️i18n/🔡️german/🟦️.ts";
import { STYLE_DE } from "../../🔨️modules/🌐️i18n/🔡️german/🎭️style.ts";
import { CatalogStore, bundledCatalog, type CatalogSource, type CategoryDocument } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { figureFrame } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { Viewer } from "../../🔨️modules/🎛️viewer/🟦️.tsx";
import { drawnStyle, renditionKey, stylingOf, styleReason, styleUnavailable, type RenditionFile, type RenditionState } from "../../🔨️modules/🎭️styles/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { DEFAULT_VIEWER, addressProblems, compareFromParams, compareToParams, viewerFromParams, viewerToParams } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { NO_FILTERS, activeFilterCount, filtersFromParams, filtersToParams, matches, type Row } from "../../🔨️modules/🔎️search/🟦️.ts";
import { walker } from "../🧰️support/🧰️.ts";

const rendition = (min: number, max: number): RenditionFile => ({ rendition: { asset: walker.id, style: "goofy", representations: { "50": { denominator: 50, validRange: { minDenominator: min, maxDenominator: max } } } } }) as unknown as RenditionFile;
const ready = (min = 20, max = 75): RenditionState => ({ state: "ready", document: rendition(min, max) });
const listed = ["realistic", "goofy"] as const;
const input = { style: "goofy", view: "dark-line", scale: 50, listed, rendition: ready() } as const;

afterEach(cleanup);

describe("🔗️ the address", () => {
  it("starts with realistic and writes only a style that differs", () => {
    expect(DEFAULT_VIEWER.style).toBe("realistic");
    expect(viewerToParams(DEFAULT_VIEWER).has("st")).toBe(false);
    for (const style of STYLE_IDS.filter((id) => id !== "realistic")) {
      const state = { ...DEFAULT_VIEWER, style, scale: 50 };
      const params = viewerToParams(state);
      expect(params.get("st")).toBe(style);
      expect(viewerFromParams(new URLSearchParams(params.toString()))).toEqual(state);
    }
  });

  it("drops an unknown style and says so, also for a measured view", () => {
    expect(viewerFromParams(new URLSearchParams("st=cubist")).style).toBe("realistic");
    expect(addressProblems(new URLSearchParams("st=cubist"), "asset").map((problem) => problem.en)).toEqual([expect.stringContaining("unknown style")]);
    expect(addressProblems(new URLSearchParams("st=goofy&view=thermal"), "asset")[0]?.de).toMatch(/Messansicht/u);
    expect(addressProblems(new URLSearchParams("st=goofy"), "asset")).toEqual([]);
  });

  it("carries the style of a comparison pane as the last token", () => {
    const panes = [
      { asset: "walking-commuter", view: "dark-line", style: "manga", viewpoint: "elevation", selection: null },
      { asset: "walking-commuter", view: "thermal", style: "realistic", viewpoint: "plan", selection: null },
    ] as const;
    const params = compareToParams({ panes, scale: 50, timeS: null });
    expect(params.getAll("p")).toEqual(["walking-commuter~dark-line~~~~manga", "walking-commuter~thermal~~plan"]);
    expect(compareFromParams(new URLSearchParams(params.toString())).panes).toEqual(panes);
    expect(addressProblems(new URLSearchParams("p=walking-commuter~dark-line~~~~cubist"), "compare")).toHaveLength(1);
  });
});

describe("🔎️ the filter", () => {
  const row = (styles: ManifestEntry["styles"]): Row => ({ status: "pending", entry: { id: "x", category: "humans", title: { en: "X", de: "X" }, heightM: 1, widthM: 1, powerW: 0, poses: [], clips: [], representations: {}, symbols: [], analytics: [], exports: [], distinction: { en: "", de: "" }, completion: "authored", styles } as unknown as ManifestEntry });

  it("round-trips sty and drops unknown styles", () => {
    const filters = filtersFromParams(new URLSearchParams("sty=goofy,retro,cubist,goofy"));
    expect(filters.styles).toEqual(["goofy", "retro"]);
    expect(filtersToParams(filters).get("sty")).toBe("goofy,retro");
    expect(filtersToParams(NO_FILTERS).has("sty")).toBe(false);
    expect(activeFilterCount(filters)).toBe(1);
  });

  it("keeps the assets that list every checked style", () => {
    const filters = { ...NO_FILTERS, styles: ["goofy", "retro"] as const };
    expect(matches(row(["realistic", "goofy", "retro"]), filters)).toBe(true);
    expect(matches(row(["realistic", "goofy"]), filters)).toBe(false);
    expect(matches(row(["realistic"]), NO_FILTERS)).toBe(true);
  });
});

describe("🚫️ why a style is not offered", () => {
  it("offers realistic always and a rendition inside its range", () => {
    expect(styleUnavailable({ ...input, style: "realistic", view: "thermal" })).toBeNull();
    expect(styleUnavailable(input)).toBeNull();
    expect(styleUnavailable({ ...input, scale: 20 })).toBeNull();
    expect(styleUnavailable({ ...input, scale: 75 })).toBeNull();
  });

  it("names the range, the missing rendition, the measured view and the failed file", () => {
    expect(styleUnavailable({ ...input, scale: 100 })).toEqual({ why: "range", scales: [50] });
    expect(styleUnavailable({ ...input, scale: 10 })).toEqual({ why: "range", scales: [50] });
    expect(styleUnavailable({ ...input, listed: ["realistic"] })).toEqual({ why: "none" });
    for (const view of ["thermal", "forces", "moments"] as const) expect(styleUnavailable({ ...input, view })).toEqual({ why: "analytic" });
    expect(styleUnavailable({ ...input, rendition: { state: "failed" } })).toEqual({ why: "failed" });
  });

  it("offers a rendition that is still loading, and draws realistic until it is ready", () => {
    const loading = { ...input, rendition: { state: "loading" } as const };
    expect(styleUnavailable(loading)).toBeNull();
    expect(drawnStyle(loading)).toBe("realistic");
    expect(drawnStyle(input)).toBe("goofy");
    expect(drawnStyle({ ...input, scale: 100 })).toBe("realistic");
    expect(drawnStyle({ ...input, view: "forces" })).toBe("realistic");
  });

  it.each(["en", "de"] as const)("explains every reason in %s with the numbers in it", (language) => {
    const t = translator(language);
    const reasons = [styleReason(t, "Goofy", 100, { why: "range", scales: [50] }), styleReason(t, "Goofy", 100, { why: "none" }), styleReason(t, "Goofy", 100, { why: "analytic" }), styleReason(t, "Goofy", 100, { why: "failed" })];
    expect(new Set(reasons).size).toBe(4);
    expect(reasons[0]).toMatch(/1:50/u);
    expect(reasons[0]).toMatch(/100/u);
    for (const reason of reasons) expect(reason).not.toMatch(/\{\w+\}/u);
  });
});

describe("🎛️ the viewer control", () => {
  const manifest = {
    $schema: "",
    version: "semio.staffage/v2",
    categories: [{ id: "humans", emoji: "", title: { en: "Humans", de: "Menschen" }, description: { en: "h", de: "h" }, folder: "humans" }],
    collections: [],
    entries: [{ id: walker.id, category: "humans", title: walker.title, heightM: 1.7, widthM: 0.5, powerW: 0, poses: [], clips: [], representations: { "500": "unavailable", "200": "authored", "100": "authored", "50": "authored" }, symbols: [], styles: ["realistic", "goofy", "retro"], analytics: [], exports: [], distinction: walker.summary, completion: "authored" }],
  } as unknown as Manifest;
  const summary = { en: "Rubber hose.", de: "Gummischlauch." };
  const catalog = (read: NonNullable<CatalogSource["rendition"]> = vi.fn(async () => rendition(20, 75))): CatalogStore => new CatalogStore({
    manifest: async () => manifest,
    category: async () => ({ assets: [walker], revisions: {} }) satisfies CategoryDocument,
    styles: async () => STYLE_IDS.map((id) => ({ id, title: { en: id, de: id }, summary, rendition: id === "realistic" ? "asset" : "file" })) as unknown as readonly Style[],
    rendition: read,
  });

  async function show(patch: Partial<typeof DEFAULT_VIEWER>, language: "en" | "de" = "en", read = vi.fn(async () => rendition(20, 75))): Promise<void> {
    const store = catalog(read);
    await store.loadManifest();
    await store.loadCategory("humans");
    render(
      <ArchiveProvider language={language} t={translator(language)} catalog={store} store={new ArchiveStore(memoryStorage(), ["dark-line"])}>
        <Viewer asset={walker} viewer={{ ...DEFAULT_VIEWER, selection: { kind: "pose", pose: "stand" }, ...patch }} onChange={() => undefined} />
      </ArchiveProvider>,
    );
  }
  const radio = (name: string): HTMLElement => screen.getByRole("radio", { name });

  it("does not fetch renditions for the realistic or measured view", async () => {
    const read = vi.fn(async () => rendition(20, 75));
    await show({}, "en", read);
    expect(read).not.toHaveBeenCalled();
    cleanup();
    await show({ style: "goofy", view: "thermal" }, "en", read);
    expect(read).not.toHaveBeenCalled();
  });

  it("reads only the selected rendition and offers retry after failure", async () => {
    const read = vi.fn(async () => rendition(20, 75)).mockRejectedValueOnce(new Error("network"));
    await show({ style: "goofy", scale: 50 }, "en", read);
    const retry = await screen.findByRole("button", { name: ENGLISH["action.retry"] });
    expect(read.mock.calls.map((call: unknown[]) => call[2])).toEqual(["goofy"]);
    fireEvent.click(retry);
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-checked")).toBe("true"));
    expect(read.mock.calls.map((call: unknown[]) => call[2])).toEqual(["goofy", "goofy"]);
  });

  it("keeps a shared rendition alive when another viewer cancels", async () => {
    let finish!: (document: RenditionFile) => void;
    const read = vi.fn<NonNullable<CatalogSource["rendition"]>>(() => new Promise((resolve) => { finish = resolve; }));
    const store = catalog(read);
    await store.loadManifest();
    const entry = manifest.entries[0]!;
    const first = new AbortController();
    const second = new AbortController();
    const a = store.loadRenditions(entry, { signal: first.signal }, "goofy");
    const b = store.loadRenditions(entry, { signal: second.signal }, "goofy");
    await waitFor(() => expect(read).toHaveBeenCalledOnce());
    first.abort();
    await a;
    expect(read.mock.calls[0]?.[3]?.aborted).toBe(false);
    finish(rendition(20, 75));
    await b;
    expect(store.getSnapshot().renditions[renditionKey(walker.id, "goofy")]?.state).toBe("ready");
  });

  it("lists the six styles after the representation and chooses goofy inside its range", async () => {
    await show({ style: "goofy", scale: 50 });
    const group = screen.getByRole("radiogroup", { name: "Style" });
    expect(group.querySelectorAll("[role=radio]")).toHaveLength(STYLE_IDS.length);
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-checked")).toBe("true"));
    expect(radio("Goofy").getAttribute("aria-disabled")).toBeNull();
    expect(radio("Manga").getAttribute("aria-disabled")).toBe("true");
    expect(radio("Manga").getAttribute("aria-description")).toMatch(/No Manga rendition/u);
  });

  it("disables goofy outside its range with the range as reason and keeps drawing realistic", async () => {
    await show({ style: "goofy", scale: 100 });
    await waitFor(() => expect(radio("Goofy").getAttribute("aria-disabled")).toBe("true"));
    expect(radio("Goofy").getAttribute("aria-description")).toMatch(/1:50, not for 1:100/u);
    expect(radio("Realistic").getAttribute("aria-checked")).toBe("true");
  });

  it("disables every other style with a measured view and says why, in German too", async () => {
    await show({ style: "goofy", scale: 50, view: "thermal" }, "de");
    const group = screen.getByRole("radiogroup", { name: "Stil" });
    for (const name of ["Goofy", "Aquarell", "Manga", "Futuristisch", "Retro"]) expect(within(group, name).getAttribute("aria-description")).toMatch(/Messansichten/u);
    expect(radio("Realistisch").getAttribute("aria-checked")).toBe("true");
  });
});

const within = (group: HTMLElement, name: string): HTMLElement => [...group.querySelectorAll<HTMLElement>("[role=radio]")].find((element) => element.textContent === name)!;

describe("📦️ the bundled catalog", () => {
  it("loads the style registry and one rendition lazily and draws it differently from the realistic asset", async () => {
    const manifest = await bundledCatalog.manifest();
    const category = manifest.categories.find(({ id }) => id === "humans")!;
    const registry = await bundledCatalog.styles!();
    expect(registry.map(({ id }) => id)).toContain("realistic");
    const file = await bundledCatalog.rendition!(category, "standing-adult", "goofy");
    expect(file?.rendition).toMatchObject({ asset: "standing-adult", style: "goofy" });
    expect(await bundledCatalog.rendition!(category, "standing-adult", "realistic")).toBeNull();
    const loaded = await bundledCatalog.asset!(category, "standing-adult");
    const styling = stylingOf(registry, "goofy", { state: "ready", document: file! });
    expect(styling).toBeDefined();
    const request = { view: "dark-solid", viewpoint: "elevation", scale: { denominator: 50 }, language: "en" } as const;
    const pose = { kind: "pose", pose: loaded!.asset.presentation.defaultPose } as const;
    const realistic = figureFrame(loaded!.asset, pose, { ...request, style: "realistic" }).scene;
    const goofy = figureFrame(loaded!.asset, pose, { ...request, style: "goofy", styling: styling! }).scene;
    expect(realistic.metadata.style).toBe("realistic");
    expect(goofy.metadata.style).toBe("goofy");
    expect(writeSvg(goofy)).not.toBe(writeSvg(realistic));
  }, 60_000);
});

describe("🌐️ the texts", () => {
  const placeholders = (text: string): string[] => [...text.matchAll(/\{(\w+)\}/gu)].map((match) => match[1]!).sort();

  it("names every style in both languages", () => {
    expect(STYLE_IDS.map((id) => ENGLISH[`style.${id}`])).toEqual(["Realistic", "Goofy", "Aquarell", "Manga", "Futuristic", "Retro"]);
    expect(STYLE_IDS.map((id) => GERMAN[`style.${id}`])).toEqual(["Realistisch", "Goofy", "Aquarell", "Manga", "Futuristisch", "Retro"]);
    expect([ENGLISH["style.label"], GERMAN["style.label"]]).toEqual(["Style", "Stil"]);
  });

  it("has every style text in English and German with the same placeholders", () => {
    expect(Object.keys(STYLE_DE).sort()).toEqual(Object.keys(STYLE_EN).sort());
    for (const key of Object.keys(STYLE_EN) as (keyof typeof STYLE_EN)[]) {
      expect(STYLE_EN[key].trim(), key).not.toBe("");
      expect(STYLE_DE[key].trim(), key).not.toBe("");
      expect(placeholders(STYLE_DE[key]), key).toEqual(placeholders(STYLE_EN[key]));
      expect(ENGLISH[key]).toBe(STYLE_EN[key]);
      expect(GERMAN[key]).toBe(STYLE_DE[key]);
    }
  });

  it("keeps the keys of the whole app equal in both languages", () => {
    expect(Object.keys(GERMAN).sort()).toEqual(Object.keys(ENGLISH).sort());
  });
});

