/** 🌍️ Season and place: the address round trip against a language-agnostic fixture checked with ajv, the map against d3-geo, the persisted event, what travels to workers and names files, and the panel by keyboard in English and German.
 * @see ./🥒️.feature — the scenarios */
import type { ReactNode } from "react";
import { act, cleanup, fireEvent, render, renderHook, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import Ajv from "ajv";
import { geoEquirectangular } from "d3-geo";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { Asset, Language } from "@teaching/staffage";
import { CONDITION_PARAMS, conditionsKey, dateText, loadStations, readConditions, shiftMonth, stationOf, startingConditions, writeConditions, type Conditions } from "../../🔨️modules/🌍️conditions/🟦️.ts";
import { SETTLE_MS, liveConditions, useConditionsAddress } from "../../🔨️modules/🌍️conditions/📡️live/🟦️.ts";
import { captionedAsset, originOf, seasonTag } from "../../🔨️modules/🌍️conditions/🧬️origin/🟦️.ts";
import { degreesAt, zoomView } from "../../🔨️modules/🌍️conditions/🗺️map/🟦️.tsx";
import { loadSeason, provideSeasonCatalog, seasonStateOf, seasonedPlant, habitatOf, stageTint } from "../../🔨️modules/🌍️conditions/🍂️engine/🟦️.ts";
import * as seasonEngine from "../../🔨️modules/🌍️conditions/🍂️engine/🟦️.ts";
import { HouseConditions } from "../../🔨️modules/🌍️conditions/☀️solar/🎛️controls.tsx";
import { YearStrip } from "../../🔨️modules/🌍️conditions/📅️year/🟦️.tsx";
import { useSeasoned } from "../../🔨️modules/🌍️conditions/🪝️season/🟦️.ts";
import { loadEngine } from "../../🔨️modules/🌍️conditions/🍂️engine/🚪️gate/🟦️.ts";
import { houseContextTag } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { houseScene } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🏞️scene/🟦️.ts";
import { dailyClimate, NORMAL_WEATHER } from "../../../../🔨️modules/🌍️climate/🟦️.ts";
import { SeasonControls, SeasonPanel } from "../../🔨️modules/🌍️conditions/🎛️panel/🟦️.tsx";
import { ArchiveProvider } from "../../🔨️modules/🧭️context/🟦️.tsx";
import { CatalogStore, bundledCatalog } from "../../🔨️modules/📚️catalog/🟦️.ts";
import { ArchiveStore, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { DrawingQueue } from "../../🔨️modules/🧮️pipeline/🏁️drawing/queue.ts";
import { depictionOptions } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { exportFilename } from "../../🔨️modules/📤️downloads/🟦️.ts";
import { modelKey, type SpatialRequest } from "../../🔨️modules/🧊️spatial/🟦️.ts";
import { VIEWS } from "@teaching/staffage";
import { getHouseSite } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { houseWeatherNormals } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { splitSeasonFlags } from "../../../../🔨️modules/📤️export/🎬️cli/🍂️season/🟦️.ts";
import { translator } from "../../🔨️modules/🌐️i18n/🟦️.ts";

const staffage = resolve(import.meta.dirname, "../../../..");
const json = (path: string) => JSON.parse(readFileSync(resolve(staffage, path), "utf8"));
const fixture: { readonly addresses: readonly { readonly query: string; readonly canonical: string; readonly conditions: Conditions | null }[]; readonly map: readonly { readonly x: number; readonly y: number; readonly longitude: number; readonly latitude: number }[]; readonly months: readonly { readonly day: number; readonly next: number; readonly previous: number }[] } = json("🧫️fixtures/🌍️conditions/🔣️.json");
const lavender: Asset = json("🗂️catalog/🌳️vegetation/lavender-bush/🔣️.json").asset;
const season = json("🧫️fixtures/🍂️season/lavender-bush/🔣️.json").season;

const write = (conditions: Conditions | null): string => {
  const params = new URLSearchParams();
  writeConditions(conditions, (name, value) => params.set(name, value));
  return params.toString();
};

beforeAll(async () => void (await loadStations()));
afterEach(() => {
  cleanup();
  document.body.replaceChildren();
});

describe("🔤️ the address", () => {
  it("reads and writes every case of the fixture, and the conditions satisfy the climate schema", () => {
    const schema = json("🧬️schema/🌍️climate/🔣️.json");
    const ajv = new Ajv({ strict: false });
    ajv.addSchema(json("🧬️schema/🔣️.json"));
    ajv.addSchema(schema);
    const validate = ajv.compile({ $ref: `${schema.$id}#/$defs/Conditions` });
    for (const entry of fixture.addresses) {
      const params = new URLSearchParams(entry.query);
      const read = readConditions((name) => params.get(name), 1);
      expect(read).toEqual(entry.conditions);
      expect(write(read)).toBe(entry.canonical);
      if (read !== null) expect(validate(read), JSON.stringify(validate.errors)).toBe(true);
    }
    expect(CONDITION_PARAMS).not.toContain("an");
  });

  it("steps months over the new year", () => {
    for (const entry of fixture.months) expect([shiftMonth(entry.day, 1), shiftMonth(entry.day, -1)]).toEqual([entry.next, entry.previous]);
  });
});

describe("🧭️ an address that names a place or a day", () => {
  const remembered = (): ArchiveStore => {
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    store.dispatch({ type: "preferences-changed", patch: { conditions: startingConditions(300) } });
    return store;
  };
  const running = (store: ArchiveStore) => renderHook(() => useConditionsAddress(), { wrapper: ({ children }: { children: ReactNode }) => <ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language="en" t={translator("en")}>{children}</ArchiveProvider> });
  const open = (hash: string): void => act(() => {
    location.hash = hash;
    dispatchEvent(new HashChangeEvent("hashchange"));
  });
  const shown = (store: ArchiveStore) => [store.getSnapshot().preferences.conditions?.place.station, store.getSnapshot().preferences.conditions?.day];

  it("wins over the remembered state in a running tab, also going back and forward, and only an address without them takes the remembered one", async () => {
    location.hash = "#/houses";
    const store = remembered();
    const view = running(store);
    await waitFor(() => expect(location.hash).toBe("#/houses?at=zurich&day=300"));
    for (const [hash, place, day] of [
      ["#/vegetation/sunflower?at=frankfurt-am-main&day=205", "frankfurt-am-main", 205],
      ["#/vegetation/sunflower?at=zurich&day=300", "zurich", 300],
      ["#/vegetation/sunflower?at=frankfurt&day=205", "frankfurt-am-main", 205],
      ["#/vegetation/sunflower?day=100", "frankfurt-am-main", 100],
      ["#/vegetation/sunflower?at=nowhere-known&day=120", "frankfurt-am-main", 120],
    ] as const) {
      open(hash);
      await waitFor(() => expect(shown(store), hash).toEqual([place, day]));
      await waitFor(() => expect(location.hash).toContain(`at=${place}&day=${day}`));
    }
    open("#/compare");
    await waitFor(() => expect(location.hash).toBe("#/compare?at=frankfurt-am-main&day=120"));
    view.unmount();
    location.hash = "";
  });
});

describe("🚩️ the command line", () => {
  it("names the conditions like the address and leaves the other flags", () => {
    const { rest, season } = splitSeasonFlags(["--asset", "apple-tree", "--season-place", "zurich", "--season-day", "135", "--season-cloud", "80", "--season-snow", "12", "--season-shelter", "greenhouse", "--season-watered", "yes"]);
    const params = new URLSearchParams("at=zurich&day=135&cl=80&snow=12&shel=greenhouse&irr=1");
    const web = readConditions((name) => params.get(name))!;
    expect(rest).toEqual(["--asset", "apple-tree"]);
    expect({ day: season!.day, weather: { anomalyK: season!.anomalyK, rainShare: season!.rainShare, cloud: season!.cloud, snowM: season!.snowM, irrigated: season!.irrigated, shelter: season!.shelter } }).toEqual({ day: web.day, weather: web.weather });
    expect(() => splitSeasonFlags(["--season-day", "400", "--season-place", "zurich"])).toThrow(/season-day/u);
  });
});

describe("🗺️ the map", () => {
  it("projects like d3-geo's equirectangular", () => {
    const projection = geoEquirectangular().scale(360 / Math.PI).translate([360, 180]);
    for (const entry of fixture.map) {
      const [longitude, latitude] = projection.invert!([entry.x, entry.y])!;
      expect(longitude).toBeCloseTo(entry.longitude, 6);
      expect(latitude).toBeCloseTo(entry.latitude, 6);
      expect((entry.x / 720) * 360 - 180).toBeCloseTo(longitude, 6);
      expect(90 - (entry.y / 360) * 180).toBeCloseTo(latitude, 6);
    }
  });
});

describe("🔍️ the large map", () => {
  it("reads and zooms like d3-geo's equirectangular projection, the point under the pointer staying put", () => {
    const view = zoomView({ longitude: 0, latitude: 0, zoom: 1 }, 4, { longitude: 8, latitude: 47 });
    expect(view.zoom).toBe(4);
    const box = { width: 900, height: 450 };
    const projection = geoEquirectangular().scale((box.width * view.zoom) / (2 * Math.PI)).center([view.longitude, view.latitude]).translate([box.width / 2, box.height / 2]);
    for (const [x, y] of [[0, 0], [450, 225], [700, 100]] as const) {
      const [longitude, latitude] = projection.invert!([x, y])!;
      expect(degreesAt(view, box, x, y).longitude).toBeCloseTo(longitude, 6);
      expect(degreesAt(view, box, x, y).latitude).toBeCloseTo(latitude, 6);
    }
    const before = degreesAt({ longitude: 0, latitude: 0, zoom: 1 }, box, 470, 107);
    const after = degreesAt(zoomView({ longitude: 0, latitude: 0, zoom: 1 }, 4, before), box, 470, 107);
    expect(after.longitude).toBeCloseTo(before.longitude, 6);
    expect(after.latitude).toBeCloseTo(before.latitude, 6);
  });
});

describe("💾️ the event", () => {
  it("coalesces a drag into one persisted preferences-changed event that satisfies the schema", async () => {
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    const events: unknown[] = [];
    store.observe((event) => events.push(event));
    const live = liveConditions(store);
    const start = startingConditions(1);
    for (let day = 1; day <= 40; day++) live.set({ ...start, day });
    expect(live.get()?.day).toBe(40);
    expect(events).toHaveLength(0);
    await new Promise((done) => setTimeout(done, SETTLE_MS + 50));
    expect(events).toHaveLength(1);
    expect(store.getSnapshot().preferences.conditions?.day).toBe(40);
    const validate = new Ajv({ strict: false }).compile(json("🎯️targets/⚛️react/🔨️modules/💾️persistence/🧬️schema/🔣️.json"));
    expect(validate({ revision: 1, event: events[0] }), JSON.stringify(validate.errors)).toBe(true);
    for (const type of ["linked-playground-accepted", "linked-playground-undone", "linked-playground-redone", "linked-playground-recovered"])
      expect(validate({ revision: 1, event: { type, playground: store.getSnapshot().playground, expected: store.getSnapshot().playground } }), type).toBe(true);
  });
});

describe("🍂️ a seasoned plant", () => {
  const habitat = () => habitatOf("lavender-bush")!;
  const conditions = { ...startingConditions(200), day: 200 };

  it("travels to workers as its authored asset and names its stage in keys and file names", async () => {
    provideSeasonCatalog({ seasons: [season] });
    const state = seasonStateOf(habitat(), conditions);
    const seasoned = seasonedPlant(lavender, (await loadSeason("lavender-bush"))!, state);
    expect(originOf(seasoned)).toEqual({ base: lavender, season, state });
    expect(seasonTag(seasoned).startsWith(state.stage)).toBe(true);
    const sent: { kind: string }[] = [];
    const queue = new DrawingQueue({ postMessage: (request) => sent.push(request), terminate: () => undefined, onmessage: null, onerror: null }, () => undefined);
    const lease = queue.retain(seasoned, depictionOptions({ view: "dark-line", style: "realistic", scale: { denominator: 100 }, language: "en", viewpoint: "elevation" }), false, () => undefined, () => undefined);
    expect(sent[0]).toMatchObject({ kind: "season", state, source: { asset: lavender } });
    lease.release();
    const query = { kind: "pose", pose: lavender.presentation.defaultPose } as const;
    const request: SpatialRequest = { view: "light-solid", style: "realistic", scale: 100, query, language: "en" };
    expect(modelKey(seasoned, request)).not.toBe(modelKey(lavender, request));
    const options = { view: "dark-line" as const, style: "realistic" as const, scale: { denominator: 100 }, language: "en" as const, viewpoint: "elevation" as const, season: { tag: "zurich-d200", text: { en: "Zurich", de: "Zürich" } } };
    expect(exportFilename(seasoned, query, options, "svg")).toMatch(/_1-100_zurich-d200\.svg$/u);
    expect(exportFilename(seasoned, query, options, "glb")).toMatch(/_zurich-d200\.glb$/u);
  });

  it("names stage, date and place in every clip and pose caption, never the stage twice", () => {
    const stage = { en: "Flowering", de: "Blüte" };
    const where = { en: "Flowering, 19 July, Zurich", de: "Blüte, 19. Juli, Zürich" };
    const pose = { ...lavender.poses[0]!, title: { en: "Flowering, Standing", de: "Blüte, Stehend" } };
    const named = captionedAsset({ ...lavender, poses: [pose] }, where, stage);
    expect(named.poses[0]!.title).toEqual({ en: "Flowering, 19 July, Zurich · Standing", de: "Blüte, 19. Juli, Zürich · Stehend" });
    expect(named.clips[0]!.title.en).toBe(`${where.en} · ${lavender.clips[0]!.title.en}`);
    expect(captionedAsset(lavender, where, stage)).toBe(captionedAsset(lavender, where, stage));
  });

  it("tints every stage with a colour of its season", () => {
    const tints = habitat().calendar.map((stage) => [stage.id, stageTint(lavender, season, stage.id)] as const);
    for (const [id, tint] of tints) expect(tint?.colour, id).toMatch(/^#[0-9a-fA-F]{6}/u);
    expect(tints.find(([id]) => id === "flowering")![1]!.kind).toBe("flower");
  });

  it("keys equal conditions equally", () => {
    expect(conditionsKey(conditions)).toBe(conditionsKey({ ...conditions }));
    expect(conditionsKey(null)).toBe("");
  });
});

describe("🗺️ the lakes", () => {
  it.each([false, true])("are the sea itself, cut out of land and verdicts, in every theme (large map %s)", async (large) => {
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    const view = render(<ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language="en" t={translator("en")}><SeasonPanel open asset={lavender} /></ArchiveProvider>);
    if (large) fireEvent.click(await screen.findByRole("button", { name: translator("en")("season.mapLarge") }, { timeout: 30_000 }));
    const scope = (): ParentNode => (large ? screen.getByRole("dialog") : view.container);
    await waitFor(() => expect(scope().querySelector("[data-season-map] [data-lakes]")?.getAttribute("d")).toBeTruthy(), { timeout: 30_000 });
    const map = scope().querySelector<SVGSVGElement>("[data-season-map] svg")!;
    const lakes = map.querySelector("[data-lakes]")!;
    expect(lakes.closest("mask")).toBeTruthy();
    expect(lakes.getAttribute("fill")).toBe("black");
    expect(map.innerHTML).not.toContain("--background");
    const water = `url(#${lakes.closest("mask")!.id})`;
    expect(map.querySelector("[data-verdict-cells]")!.closest("[mask]")!.getAttribute("mask")).toBe(water);
    expect(map.querySelector("[data-land]")!.closest("[mask]")!.getAttribute("mask")).toBe(water);
  });
});

describe("🗜️ the compact panel", () => {
  const mountDense = async (language: Language, day: number | null) => {
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    if (day !== null) store.dispatch({ type: "preferences-changed", patch: { conditions: startingConditions(day) } });
    const view = render(<ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language={language} t={translator(language)}><SeasonPanel dense /></ArchiveProvider>);
    return { store, ...view };
  };

  it.each(["en", "de"] as const)("shows place, date, year slider and climate in one row in %s and opens to the full controls by keyboard", async (language) => {
    const t = translator(language);
    const user = userEvent.setup();
    const { store, container } = await mountDense(language, 200);
    const row = await waitFor(() => container.querySelector<HTMLElement>("[data-season-compact]")!);
    await waitFor(() => expect(row.querySelector("[data-season-summary]")?.textContent).toMatch(/°C/u), { timeout: 30_000 });
    expect(row.textContent).toContain(stationOf("zurich" as never)!.title[language]);
    expect(row.textContent).toContain(dateText(200, language));
    expect(container.querySelector("[data-season-map]")).toBeNull();
    const toggle = screen.getByRole("button", { name: t("season.title") });
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    const slider = screen.getByRole("slider", { name: t("season.day") });
    expect(slider.getAttribute("aria-valuetext")).toBe(dateText(200, language));
    fireEvent.keyDown(slider, { key: "PageUp" });
    expect(liveConditions(store).get()!.day).toBe(shiftMonth(200, 1));
    fireEvent.change(slider, { target: { value: "15" } });
    expect(liveConditions(store).get()!.day).toBe(15);
    toggle.focus();
    await user.keyboard("{Enter}");
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    await waitFor(() => expect(container.querySelector("[data-season-map]")).toBeTruthy(), { timeout: 30_000 });
    expect(container.querySelector("[data-season-compact]")).toBeNull();
    await user.keyboard("{Enter}");
    expect(container.querySelector("[data-season-compact]")).toBeTruthy();
    await user.click(screen.getByRole("button", { name: t("season.asDrawn") }));
    expect(liveConditions(store).get()).toBeNull();
  });

  it("is only its disclosure while the plants are as drawn, and leaves out the legend of what is not drawn", async () => {
    const { container } = await mountDense("en", null);
    expect(container.querySelector("[data-season-compact]")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: translator("en")("season.title") }));
    await waitFor(() => expect(container.querySelector("[data-season-year] input[type=range]")).toBeTruthy(), { timeout: 30_000 });
    expect(container.textContent).not.toContain(translator("en")("season.planting"));
  });
});

const mountPanel = async (language: Language, asset: Asset) => {
  const store = new ArchiveStore(memoryStorage(), VIEWS);
  store.dispatch({ type: "preferences-changed", patch: { language } });
  const rendered = render(<ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language={language} t={translator(language)}><SeasonPanel open asset={asset} /><button type="button">after</button></ArchiveProvider>);
  await waitFor(() => expect(rendered.container.querySelector("[data-station]")).toBeTruthy(), { timeout: 30_000 });
  act(() => liveConditions(store).set(startingConditions(200)));
  await waitFor(() => expect(rendered.container.querySelector("[data-stage-span]")).toBeTruthy(), { timeout: 30_000 });
  return { store, ...rendered };
};

describe("🏡️ house exterior weather", () => {
  it("seasons a preview or comparison house from its site without saved conditions", async () => {
    await loadEngine();
    const house: Asset = json("🗂️catalog/🏠️houses/hillside-badminton-house/🔣️.json").asset;
    const site = getHouseSite(house.id)!;
    const days = dailyClimate(houseWeatherNormals(house.id)!);
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    vi.useFakeTimers();
    vi.setSystemTime(new Date("2026-01-01T12:00:00Z"));
    try {
      const wrapper = ({ children }: { children: ReactNode }) => <ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language="en" t={translator("en")}>{children}</ArchiveProvider>;
      const result = renderHook(() => useSeasoned(house), { wrapper });
      const expected = houseScene(house, site, { year: 2026, month: 1, day: 1, hour: 12 }, NORMAL_WEATHER, { normal: days, actual: days });
      expect(houseContextTag(result.result.current.asset)).toBe(houseContextTag(expected));
      expect(houseContextTag(expected)).toContain("-damp-");
      expect(liveConditions(store).get()).toBeNull();
      const plant = renderHook(() => useSeasoned(lavender), { wrapper });
      expect(plant.result.current.asset).toBe(lavender);
      plant.unmount();
      result.unmount();
    } finally {
      vi.useRealTimers();
    }
  });

  it("uses exterior air for a house and room air for a generic figure", () => {
    const site = getHouseSite("hillside-badminton-house")!;
    const normals = houseWeatherNormals("hillside-badminton-house")!;
    const conditions = { place: site, day: 1, weather: { anomalyK: -3, rainShare: 1, irrigated: false, shelter: "open" as const } };
    const room = { ...conditions, weather: { ...conditions.weather, shelter: "room" as const } };
    expect(seasonEngine.airOf(room, site, normals)).toEqual(seasonEngine.airOf(conditions, site, normals));
    expect(seasonEngine.airOf(room, undefined, normals)!.airTempC).toBeGreaterThan(seasonEngine.airOf(conditions, undefined, normals)!.airTempC + 10);
  });

  it("keeps plant shelter while showing and editing outdoor house weather", async () => {
    const house: Asset = json("🗂️catalog/🏠️houses/hillside-badminton-house/🔣️.json").asset;
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    const live = liveConditions(store);
    const initial = { ...startingConditions(1), weather: { anomalyK: -3, rainShare: 1, irrigated: false, shelter: "room" as const } };
    act(() => live.set(initial));
    const view = render(<ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language="en" t={translator("en")}><SeasonControls asset={house} open={{ weather: true }} /></ArchiveProvider>);
    await waitFor(() => expect(view.container.querySelector("[data-season-values]")).toBeTruthy(), { timeout: 30_000 });
    expect(screen.queryByRole("radiogroup", { name: translator("en")("season.shelter") })).toBeNull();
    expect(view.container.querySelector("[data-season-values]")!.textContent).toContain("-4.8");
    const anomaly = view.container.querySelector<HTMLElement>('[data-quantity="anomalyK"]')!;
    fireEvent.change(within(anomaly).getByRole("slider"), { target: { value: "-2" } });
    expect(live.get()!.weather.shelter).toBe("room");
    expect(live.get()!.weather.anomalyK).toBe(-2);
    fireEvent.click(screen.getByRole("button", { name: translator("en")("season.resetWeather") }));
    expect(live.get()!.weather.shelter).toBe("room");
    expect(live.get()!.weather.anomalyK).toBe(0);
  });
});

describe("🕰️ the repeated civil hour", () => {
  it.each([
    ["en", "Repeated hour", "Earlier occurrence", "Later occurrence", /clock change/],
    ["de", "Wiederholte Stunde", "Erstes Vorkommen", "Zweites Vorkommen", /Zeitumstellung/],
  ] as const)("selects the second occurrence and distinguishes a missing time in %s", (language, groupName, earlierName, laterName, missing) => {
    const site = getHouseSite("slope-cantilever-house")!;
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    const live = liveConditions(store);
    const initial: Conditions = { ...startingConditions(302), calendar: { year: 2028, month: 10, day: 29, hour: 1 } };
    const previousAddress = window.location.href;
    act(() => live.set(initial));
    const onLight = vi.fn();
    const view = render(<ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language={language} t={translator(language)}><HouseConditions site={site} onLight={onLight} /></ArchiveProvider>);
    try {
      const group = within(screen.getByRole("group", { name: groupName }));
      const output = view.container.querySelector("output")!;
      const first = output.textContent;
      expect((group.getByRole("radio", { name: earlierName }) as HTMLInputElement).checked).toBe(true);
      fireEvent.click(group.getByRole("radio", { name: laterName }));
      expect(live.get()!.calendar).toEqual({ ...initial.calendar, occurrence: "later" });
      expect(output.textContent).not.toBe(first);
      expect(new URLSearchParams(location.hash.split("?")[1]).get("occurrence")).toBe("later");
      act(() => live.set({ ...initial, day: 85, calendar: { year: 2028, month: 3, day: 26, hour: 1 } }));
      expect(screen.queryByRole("group", { name: groupName })).toBeNull();
      expect(screen.getByRole("status").textContent).toMatch(missing);
    } finally {
      view.unmount();
      window.history.replaceState(null, "", previousAddress);
    }
  });
});

describe("📅️ selected-day weather", () => {
  it("keys daily weather by its selected day, including explicit zero", () => {
    const rome = json("🧫️fixtures/🌍️climate/🔣️.json").stations.find((station: { id: string }) => station.id === "rome");
    const place = { longitude: rome.at[0], latitude: rome.at[1], elevationM: rome.elevationM };
    const normal = { anomalyK: 0, rainShare: 1, irrigated: false, shelter: "open" } as const;
    expect(seasonEngine.siteClimate(place, normal, rome.normals, 15)).toBe(seasonEngine.siteClimate(place, normal, rome.normals, 16));
    for (const key of ["rainMm", "cloud", "windMS", "snowM"] as const) {
      const weather = { ...normal, [key]: 0 };
      const first = seasonEngine.siteClimate(place, weather, rome.normals, 15);
      const second = seasonEngine.siteClimate(place, weather, rome.normals, 16);
      expect(first).not.toBe(second);
      expect(first.days[14]![key]).toBe(0);
      expect(second.days[15]![key]).toBe(0);
    }
  });

  it("shows the same rainfall-sensitive stage in the year strip as the plant", () => {
    const rome = json("🧫️fixtures/🌍️climate/🔣️.json").stations.find((station: { id: string }) => station.id === "rome");
    const habitat = json("🗂️catalog/🌳️vegetation/agave/🌱️habitat/🔣️.json").habitat;
    const stations = seasonEngine.stations();
    seasonEngine.provideSeasonCatalog({ stations: [rome] });
    const conditions: Conditions = { place: { longitude: rome.at[0], latitude: rome.at[1], elevationM: rome.elevationM }, day: 206, weather: { anomalyK: 0, rainShare: 1, rainMm: 500, irrigated: false, shelter: "open" } };
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    const view = render(<ArchiveProvider store={store} catalog={new CatalogStore(bundledCatalog)} language="en" t={translator("en")}><YearStrip conditions={conditions} engine={seasonEngine} habitat={habitat} onDay={() => undefined} onPause={() => undefined} /></ArchiveProvider>);
    const stage = seasonEngine.seasonStateOf(habitat, conditions).stage;
    expect(stage).toBe("summer-turgid");
    expect(view.container.querySelector("[data-season-stage]")?.getAttribute("data-season-stage")).toBe(stage);
    seasonEngine.provideSeasonCatalog({ stations });
  });
});

describe("⌨️ keyboard and screen reader", () => {
  it.each(["en", "de"] as const)("names map, year, stages and weather in %s, in reading order and without a trap", async (language) => {
    const t = translator(language);
    const user = userEvent.setup();
    const { container } = await mountPanel(language, lavender);
    const map = screen.getByRole("application", { name: new RegExp(t("season.map", { place: "Z" }).split("Z")[0]!, "u") });
    expect(document.getElementById(map.getAttribute("aria-describedby")!)!.textContent).toBe(t("season.mapKeys"));
    const slider = screen.getByRole("slider", { name: t("season.day") });
    const stages = screen.getAllByRole("group", { name: t("season.stages") });
    expect(stages).toHaveLength(2);
    const segments = [...stages[0]!.querySelectorAll<HTMLButtonElement>("[data-stage-span]")];
    const titles = habitatOf("lavender-bush")!.calendar.map((stage) => stage.title[language]);
    for (const segment of segments) expect(titles.some((title) => segment.getAttribute("aria-label")!.startsWith(`${title}: `))).toBe(true);
    const reachable = segments.filter((segment) => segment.tabIndex === 0).map((segment) => segment.dataset.stageSpan);
    expect(new Set(reachable).size).toBe(reachable.length);
    const rows = ["anomalyK", "rainShare", "seasonCloud", "seasonWind", "snowM"].map((key) => {
      const row = container.querySelector<HTMLElement>(`[data-quantity="${key}"]`)!;
      const name = t(`quantity.${key}` as never);
      const field = within(row).getByRole("textbox", { name: new RegExp(name, "u") });
      expect(within(row).getByRole("slider", { name: new RegExp(name, "u") })).toBeTruthy();
      expect(within(row).getByRole("button", { name: t("quantity.reset", { name }) })).toBeTruthy();
      return field;
    });
    const order = [map, screen.getByRole("button", { name: t("season.mapLarge") }), screen.getByRole("textbox", { name: t("season.latitude") }), screen.getByRole("button", { name: t("season.play") }), segments[0]!, slider, ...rows];
    for (let index = 1; index < order.length; index++) expect(order[index - 1]!.compareDocumentPosition(order[index]!) & Node.DOCUMENT_POSITION_FOLLOWING, String(index)).toBeTruthy();
    expect([...container.querySelectorAll<HTMLElement>("[tabindex]")].every((element) => element.tabIndex <= 0)).toBe(true);
    const after = screen.getByRole("button", { name: "after" });
    const visited = new Set<Element>();
    for (let step = 0; step < 300 && document.activeElement !== after; step++) {
      await user.tab();
      visited.add(document.activeElement!);
    }
    expect(document.activeElement).toBe(after);
    for (const stop of order) expect(visited.has(stop), stop.outerHTML.slice(0, 120)).toBe(true);
  });

  it.each(["en", "de"] as const)("keeps Tab inside the large map in %s and leaves it by Escape", async (language) => {
    const t = translator(language);
    const user = userEvent.setup();
    await mountPanel(language, lavender);
    const opener = screen.getByRole("button", { name: t("season.mapLarge") });
    opener.focus();
    await user.keyboard("{Enter}");
    const dialog = screen.getByRole("dialog", { name: t("season.mapLarge") });
    const large = within(dialog).getByRole("application");
    expect(document.activeElement).toBe(large);
    expect(document.getElementById(large.getAttribute("aria-describedby")!)!.textContent).toBe(t("season.mapLargeKeys"));
    const stops = [t("viewer.zoomIn"), t("season.mapWorld"), t("season.mapClose")].map((name) => within(dialog).getByRole("button", { name }));
    const visited = new Set<Element>();
    for (let step = 0; step < 8; step++) {
      await user.tab();
      expect(dialog.contains(document.activeElement)).toBe(true);
      visited.add(document.activeElement!);
    }
    for (const stop of [...stops, large]) expect(visited.has(stop)).toBe(true);
    for (let step = 0; step < 8; step++) {
      await user.tab({ shift: true });
      expect(dialog.contains(document.activeElement)).toBe(true);
    }
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(opener);
  });
});

describe("♿️ the panel", () => {
  const mount = (language: Language, asset?: Asset) => {
    const store = new ArchiveStore(memoryStorage(), VIEWS);
    store.dispatch({ type: "preferences-changed", patch: { language } });
    const catalog = new CatalogStore(bundledCatalog);
    return { store, ...render(<ArchiveProvider store={store} catalog={catalog} language={language} t={translator(language)}><SeasonPanel open {...(asset === undefined ? {} : { asset })} /></ArchiveProvider>) };
  };

  it.each([["en", "Season and place", "As drawn", "Latitude"], ["de", "Jahreszeit und Ort", "Wie gezeichnet", "Breite"]] as const)("speaks %s, moves the place by arrow keys, the year by keys and returns to as drawn", async (language, title, asDrawn, latitude) => {
    const { store, container } = mount(language, lavender);
    expect(screen.getByRole("button", { name: new RegExp(title, "u") })).toBeTruthy();
    const back = screen.getByRole("button", { name: asDrawn });
    expect(back.getAttribute("aria-pressed")).toBe("true");
    await waitFor(() => expect(container.querySelector("[data-station]")).toBeTruthy(), { timeout: 30_000 });
    const live = liveConditions(store);
    const map = container.querySelector<HTMLElement>("[data-season-map]")!;
    fireEvent.click(container.querySelector<HTMLElement>('[data-station="zurich"]')!);
    const before = live.get()!.place.latitude;
    act(() => void fireEvent.keyDown(map, { key: "ArrowUp" }));
    expect(live.get()!.place.latitude).toBeCloseTo(before + 1, 6);
    act(() => void fireEvent.keyDown(map, { key: "ArrowRight", shiftKey: true }));
    expect(live.get()!.place.longitude).toBeGreaterThan(10);
    expect((screen.getByRole("textbox", { name: latitude }) as HTMLInputElement).value).toBe(String(live.get()!.place.latitude));
    const slider = container.querySelector<HTMLInputElement>('[data-season-year] input[type="range"]')!;
    fireEvent.change(slider, { target: { value: "135" } });
    act(() => void fireEvent.keyDown(slider, { key: "PageUp" }));
    expect(live.get()!.day).toBe(166);
    expect(slider.getAttribute("aria-valuetext")).toBeTruthy();
    await waitFor(() => expect(container.textContent).toContain(translator(language)("season.planting")), { timeout: 30_000 });
    await waitFor(() => expect(container.querySelector("[data-verdict]")).toBeTruthy());
    expect(within(container as HTMLElement).getAllByRole("listitem").length).toBeGreaterThan(3);
    fireEvent.click(screen.getByRole("button", { name: translator(language)("season.mapLarge") }));
    const dialog = screen.getByRole("dialog");
    const large = dialog.querySelector<HTMLElement>("[data-season-map]")!;
    expect(document.activeElement).toBe(large);
    act(() => void fireEvent.keyDown(large, { key: "+" }));
    expect(Number(large.dataset.zoom)).toBeGreaterThan(1);
    act(() => void fireEvent.keyDown(window, { key: "Escape" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    fireEvent.click(back);
    expect(live.get()).toBeNull();
    expect(back.getAttribute("aria-pressed")).toBe("true");
  });
});
