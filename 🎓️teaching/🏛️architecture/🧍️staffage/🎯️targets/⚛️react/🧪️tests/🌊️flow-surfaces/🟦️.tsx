/** 🌊️ The thermodynamic flow on the surfaces that stand figures side by side: every pane of the comparison has the air controls of the viewer of its own and keeps its air in its address token; the playgrounds (section, plan, 3D) show the flow of every placement under one air with the same controls.
 * The projection of a placed figure on its stage, the standing of a part in the 3D scene and the token of an air are checked against the numpy and scipy oracle (`🐍️.py`, the fixture `placed-flow`); the pages are rendered with the real flow solver, in English and German.
 * @see ./🥒️.feature — the scenarios
 * @see ./🐍️.py — the oracle of the fixture */
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { VIEWS, project } from "@teaching/staffage";
import type { Manifest, PlanarViewpoint } from "@teaching/staffage";
import { ComparePage } from "../../🔨️modules/⚖️compare/🟦️.tsx";
import { DEFAULT_AIR, airFromToken, airToken, isDefaultAir, type AirView } from "../../🔨️modules/🌊️flow/🌬️air/🟦️.ts";
import { placedProjection, type Placing } from "../../🔨️modules/🌊️flow/🖥️stage/🟦️.ts";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { CatalogStore, type CategoryDocument } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { ArchiveStore, TRACK_DEFAULTS, memoryStorage, type Placement } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { PlaygroundPage } from "../../🔨️modules/🧪️playground/🟦️.tsx";
import { compareFromParams, compareToParams, formatAddress, parseAddress, type CompareState } from "../../🔨️modules/🗺️routing/🟦️.ts";
import { standingOf } from "../../🔨️modules/🧊️spatial/🌊️projection/🟦️.ts";
import { walker } from "../🧰️support/🧰️.ts";

vi.mock("@semio-tech/ui-react/chrome", async (original) => ({ ...(await original<Record<string, unknown>>()), Icon: () => null }));

type Fixture = {
  readonly projection: readonly { readonly viewpoint: PlanarViewpoint; readonly placing: Placing; readonly points: readonly { readonly at: readonly [number, number, number]; readonly px: readonly [number, number] }[] }[];
  readonly standing: readonly { readonly standing: { readonly xM: number; readonly zM: number; readonly yawDeg: number; readonly rootM: number }; readonly points: readonly { readonly local: readonly [number, number, number]; readonly scene: readonly [number, number, number] }[] }[];
  readonly tokens: readonly { readonly air: AirView; readonly token: string }[];
};
const fixture: Fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🧫️fixtures/🌊️placed-flow/🔣️.json"), "utf8"));
const LONG = 600_000;

describe("📍️ where the world of a placed figure lands", () => {
  it("places every point of the fixture on the stage where numpy places it", () => {
    expect(fixture.projection.length).toBe(8);
    for (const { viewpoint, placing, points } of fixture.projection) {
      const projection = placedProjection(placing, viewpoint);
      expect(projection.pxPerMm).toBe(placing.pxPerMm);
      for (const { at, px } of points) {
        const out: [number, number] = [0, 0];
        expect(projection.project({ x: at[0], y: at[1], z: at[2] }, out)).toBe(true);
        expect(out[0]).toBeCloseTo(px[0], 6);
        expect(out[1]).toBeCloseTo(px[1], 6);
      }
    }
  });

  it("looks from the eye of the viewpoint, flipped with a mirrored elevation and unmoved by a turn in the plan", () => {
    const placing: Placing = { xPx: 0, groundPx: 0, rootM: 0, mmPerMetre: 10, pxPerMm: 1, yawDeg: 40, mirrored: false };
    const probe = project("elevation", { x: 0, y: 0, z: 1 });
    expect(probe.y).toBe(0);
    const front = placedProjection({ ...placing, yawDeg: 0 }, "elevation").eye as { toward: { z: number } };
    const flipped = placedProjection({ ...placing, yawDeg: 0, mirrored: true }, "elevation").eye as { toward: { z: number } };
    expect(flipped.toward.z).toBe(-front.toward.z);
    expect(placedProjection(placing, "plan").eye).toEqual(placedProjection({ ...placing, yawDeg: 0, mirrored: true }, "plan").eye);
  });

  it("stands a part in the 3D scene where scipy stands it", () => {
    for (const { standing, points } of fixture.standing) {
      const frame = standingOf(standing);
      for (const { local, scene } of points) {
        const [x, z] = frame.place(local[0], local[2]);
        expect(x).toBeCloseTo(scene[0], 6);
        expect(local[1]).toBe(scene[1]);
        expect(z).toBeCloseTo(scene[2], 6);
        const [back, side] = frame.unplace(x - standing.xM, z - standing.zM);
        expect(back + standing.rootM).toBeCloseTo(local[0], 6);
        expect(side).toBeCloseTo(local[2], 6);
      }
    }
  });
});

describe("🔤️ the air of a pane as a token", () => {
  it("writes the changed values of the fixture in the fixed order and reads them back", () => {
    for (const { air, token } of fixture.tokens) {
      expect(airToken(air), token).toBe(token);
      const back = airFromToken(token);
      expect(back.preset).toBe(air.preset);
      expect(back.flow).toEqual(air.flow);
      expect(back.environment).toEqual(air.environment);
      expect(back.flowSettings).toEqual(air.flowSettings);
      expect(back.flowDetail).toEqual(air.flowDetail);
    }
    expect(fixture.tokens.map((entry) => isDefaultAir(entry.air))).toEqual([true, false, false, false, false]);
    expect(isDefaultAir(DEFAULT_AIR)).toBe(true);
  });

  it("ignores what is unknown, out of range or set to its default", () => {
    expect(isDefaultAir(airFromToken("nonsense;wind:abc;:5;env:no-such-preset;rh:1e9;seed:1"))).toBe(false);
    expect(airFromToken("wind:abc;env:no-such-preset;seed:1")).toEqual(DEFAULT_AIR);
    expect(airFromToken("rh:1000").environment).toEqual({ relativeHumidity: 1 });
  });

  it("keeps the air of every pane through the address, a WHATWG URL and a pane without air", () => {
    const state: CompareState = {
      panes: [
        { asset: "walking-commuter", view: "thermal", style: "realistic", viewpoint: "elevation", selection: { kind: "pose", pose: "stand" } },
        { asset: "walking-commuter", view: "thermal", style: "realistic", viewpoint: "plan", selection: null, air: airFromToken("env:summer-humid;wind:3;wdir:90;rh:95;fl:s,f;z0:0.1;wp:log") },
      ],
      scale: 50,
      timeS: null,
    };
    const hash = formatAddress({ page: "compare" }, compareToParams(state));
    const url = new URL(`https://archive.test/${hash}`);
    const { params } = parseAddress(url.hash);
    const back = compareFromParams(params);
    expect(back).toEqual(state);
    expect(back.panes[0]!.air).toBeUndefined();
    expect(back.panes[1]!.air!.environment).toEqual({ relativeHumidity: 0.95, windMS: 3, windDirectionDeg: 90 });
    expect(back.panes[1]!.air!.flow).toEqual(["streams", "fog"]);
  });
});

const entry = { id: walker.id, category: "humans", title: walker.title, heightM: walker.dimensions.heightM, widthM: walker.dimensions.widthM, powerW: 0, poses: [], clips: [], representations: { "500": "unavailable", "200": "authored", "100": "authored", "50": "authored" }, symbols: [{ id: "position-dot", semantics: "true-position" }, { id: "figure-block", semantics: "true-extent" }], styles: ["realistic"], analytics: ["thermal", "structural"], exports: [], distinction: walker.summary, completion: "authored" };
const manifest = { $schema: "", version: "semio.staffage/v2", categories: [{ id: "humans", emoji: "", title: { en: "Humans", de: "Menschen" }, description: { en: "h", de: "h" }, folder: "humans" }], collections: [], entries: [entry] } as unknown as Manifest;

async function open(page: "compare" | "playground", hash: string, language: "en" | "de" = "en"): Promise<ArchiveStore> {
  window.location.hash = `#/${page}${hash}`;
  const catalog = new CatalogStore({ manifest: async () => manifest, category: async () => ({ assets: [walker], revisions: {} }) satisfies CategoryDocument });
  await catalog.loadManifest();
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  store.dispatch({ type: "preferences-changed", patch: { motion: "reduced", language } });
  render(
    <ArchiveProvider language={language} t={translator(language)} catalog={catalog} store={store}>
      {page === "compare" ? <ComparePage view={{ opened: true, revealed: false }} /> : <PlaygroundPage view={{ opened: true, revealed: false }} />}
    </ArchiveProvider>,
  );
  return store;
}

beforeEach(() => {
  window.location.hash = "";
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ x: 0, y: 0, left: 0, top: 0, right: 640, bottom: 400, width: 640, height: 400, toJSON: () => ({}) });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
});
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  window.location.hash = "";
});

const unfold = (root: ParentNode, section: string): void => {
  const fold = root.querySelector<HTMLElement>(`[data-air-section=${section}]`)!;
  if (!fold.hasAttribute("data-open")) fireEvent.click(within(fold).getAllByRole("button")[0]!);
};
const winds = (root: ParentNode): (string | null)[] => [...root.querySelectorAll("[data-flow]")].map((layer) => layer.getAttribute("data-wind"));
const allReady = (root: ParentNode, count: number): Promise<void> => waitFor(() => {
  const layers = [...root.querySelectorAll("[data-flow]")];
  expect(layers).toHaveLength(count);
  expect(layers.every((layer) => layer.getAttribute("data-flow") === "ready")).toBe(true);
}, { timeout: LONG, interval: 50 });

describe("⚖️ every pane of the comparison has its own air", () => {
  const panes = "?p=reference-walker~thermal~pose.stand~~life:2&p=reference-walker~thermal~pose.stand~~life:2;wind:3;wdir:90";

  it.each([["en", "Air and flow of pane 2"], ["de", "Luft und Strömung von Feld 2"]] as const)("shows two airs side by side, named in %s, each with the wind, humidity and temperature controls", async (language, name) => {
    await open("compare", panes, language);
    const second = (await screen.findByText(name, { selector: "summary" })).closest("details")!;
    const first = document.querySelector<HTMLElement>('[data-compare-air="0"]')!;
    expect(first).toBeTruthy();
    fireEvent.click(within(second).getByText(name));
    unfold(second, "environment");
    for (const key of ["windMS", "windDirectionDeg", "relativeHumidity", "airTempC"]) expect(second.querySelector(`[data-quantity=${key}]`), key).toBeTruthy();
    expect(second.querySelectorAll("[data-wind-dial]")).toHaveLength(1);
    expect(second.querySelector<HTMLInputElement>("[data-quantity=windMS] input[type=text]")!.value).toBe(language === "en" ? "3.0" : "3,0");
    await allReady(document, 2);
    const [one, two] = winds(document);
    expect(one).toBe("0.2 180");
    expect(two).toBe("3 90");
  }, LONG);

  it("changes the air of one pane only and writes it into that pane's token", async () => {
    await open("compare", panes);
    const firstTitle = "Air and flow of pane 1";
    fireEvent.click(await screen.findByText(firstTitle, { selector: "summary" }));
    const first = document.querySelector<HTMLElement>('[data-compare-air="0"]')!;
    unfold(first, "environment");
    const humidity = first.querySelector<HTMLInputElement>("[data-quantity=relativeHumidity] input[type=range]")!;
    fireEvent.change(humidity, { target: { value: "95" } });
    await waitFor(() => expect(decodeURIComponent(window.location.hash)).toMatch(/p=reference-walker~thermal~pose\.stand~~rh:95;life:2&p=reference-walker~thermal~pose\.stand~~wind:3;wdir:90;life:2/u));
    fireEvent.click(within(first).getByRole("button", { name: "Back to the default: Relative humidity" }));
    await waitFor(() => expect(decodeURIComponent(window.location.hash)).not.toContain("rh:95"));
    const dial = first.querySelector<HTMLElement>("[data-wind-dial]")!;
    fireEvent.keyDown(dial, { key: "ArrowUp", shiftKey: true });
    await waitFor(() => expect(decodeURIComponent(window.location.hash)).toMatch(/~~wind:1\.2;life:2&p=/u));
    await allReady(document, 2);
    expect(winds(document)).toEqual(["1.2 180", "3 90"]);
  }, LONG);

  it("lets a pane that is not thermal go without air controls", async () => {
    await open("compare", "?p=reference-walker~dark-line&p=reference-walker~thermal~pose.stand");
    await screen.findByText("Air and flow of pane 2", { selector: "summary" });
    expect(document.querySelector('[data-compare-air="0"]')).toBeNull();
  }, LONG);
});

const placement = (id: string, xM: number, extra: Partial<Placement> = {}): Placement => ({ id, asset: walker.id, xM, zM: 0, yawDeg: 0, pick: { kind: "pose", pose: "stand" }, offsetS: 0, mirrored: false, ...TRACK_DEFAULTS, ...extra });

describe("🧪️ the playgrounds carry the flow", () => {
  const thermal = async (hash: string, language: "en" | "de" = "en", placements = [placement("one", 2), placement("two", 6, { mirrored: true, yawDeg: 90 })]): Promise<ArchiveStore> => {
    const store = await open("playground", hash, language);
    act(() => {
      store.dispatch({ type: "playground-configured", patch: { view: "thermal", scale: 50 } });
      for (const next of placements) store.dispatch({ type: "placement-added", placement: next });
    });
    return store;
  };

  it("shows the flow of every placement of the section, under the air of the controls", async () => {
    await thermal("");
    await waitFor(() => expect(document.querySelectorAll("[data-placed-flow]")).toHaveLength(2));
    const summary = await screen.findByText("Air and flow of the thermal view", { selector: "summary" });
    fireEvent.click(summary);
    const controls = summary.closest("details")!;
    expect(controls.textContent).toContain(walker.title.en);
    const seed = controls.querySelector<HTMLElement>("[data-air-section=turbulence] button")!;
    fireEvent.click(seed);
    fireEvent.change(controls.querySelector<HTMLInputElement>("[data-quantity=lifeS] input[type=range]")!, { target: { value: "2" } });
    await allReady(document.querySelector('[data-stage="section"]')!, 2);
    fireEvent.click(within(controls).getByRole("radio", { name: "Logarithmic" }));
    const dial = controls.querySelector<HTMLElement>("[data-wind-dial]")!;
    fireEvent.keyDown(dial, { key: "ArrowUp", shiftKey: true });
    await waitFor(() => expect(winds(document.querySelector('[data-stage="section"]')!)).toEqual(["1.2 180", "1.2 180"]), { timeout: LONG, interval: 50 });
    fireEvent.click(within(controls).getByRole("checkbox", { name: "Stream lines" }));
    fireEvent.click(within(controls).getByRole("checkbox", { name: "Moving particles" }));
    fireEvent.click(within(controls).getByRole("checkbox", { name: "Water vapour" }));
    fireEvent.click(within(controls).getByRole("checkbox", { name: "Fog (condensation)" }));
    await waitFor(() => expect(document.querySelectorAll("[data-placed-flow]")).toHaveLength(0));
  }, LONG);

  it("shows no flow outside the thermal view and none on the page behind the glass", async () => {
    const store = await thermal("", "en", [placement("one", 2)]);
    await waitFor(() => expect(document.querySelectorAll("[data-placed-flow]")).toHaveLength(1));
    act(() => store.dispatch({ type: "playground-configured", patch: { view: "dark-line" } }));
    await waitFor(() => expect(document.querySelectorAll("[data-placed-flow]")).toHaveLength(0));
    expect(screen.queryByText("Air and flow of the thermal view", { selector: "summary" })).toBeNull();
  }, LONG);

  it("carries the same flow and controls to the floor plan, in German", async () => {
    await thermal("/plan", "de");
    await waitFor(() => expect(document.querySelectorAll('[data-stage="plan"] [data-placed-flow]')).toHaveLength(2));
    const summary = await screen.findByText("Luft und Strömung der Thermalansicht", { selector: "summary" });
    fireEvent.click(summary);
    const controls = summary.closest("details")!;
    expect(controls.textContent).toContain("Als Standard sind die Werte von");
    expect(within(controls).getByRole("checkbox", { name: "Stromlinien" })).toBeTruthy();
    expect(controls.querySelector("[data-wind-dial]")!.getAttribute("data-wind-dial")).toBe("plan");
    await waitFor(() => expect(document.querySelector('[data-stage="plan"] [data-flow]')!.getAttribute("lang")).toBe("de"));
  }, LONG);
});
