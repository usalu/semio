/** 🧪️ `TiledMapHost` place lookup: typed coordinates, the Photon geocoder over a stubbed fetch (no request leaves the test), the finder's online entry and the framing, checked against Ajv and d3-geo. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createShellI18nInstance, disposeShellI18nInstance, UiI18nProvider } from "@semio-tech/ui-react";
import Ajv from "ajv";
import { geoMercator } from "d3-geo";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createPhotonGeocoder, parsePhotonReply, photonRequestUrl, type MapGeocoder } from "../../🌐️geocoder/🟦️.ts";
import { MapPlaceFinder } from "../../🔍️place-finder/🟦️.tsx";
import { parseMapCoordinates } from "../../🔎️place-search/🟦️.ts";
import { mapExtentFraming } from "../../🧭️map-navigation/🟦️.ts";
import type { MapLonLat } from "../../📐️map-parsing/🟦️.ts";
import fixture from "../🧫️fixtures/🌐️place-lookup/🔣️.json";

const { request, reply } = fixture;
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
const ask = (geocoder: MapGeocoder, signal = new AbortController().signal) => geocoder.search("Bern", { language: "en", near: null, signal });

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("typed coordinates", () => {
  it.each(fixture.coordinates)("reads $text", ({ text, at }) => {
    const read = parseMapCoordinates(text);
    if (!at) return expect(read).toBeNull();
    at.forEach((value, index) => expect(read![index]).toBeCloseTo(value, 9));
  });
});

describe("photon geocoder", () => {
  it("asks with the query, the limit, the language and the rounded view centre", () => {
    expect(photonRequestUrl(request.endpoint, request.query, request.language, request.near as unknown as MapLonLat)).toBe(request.url);
    expect(new URL(photonRequestUrl(request.endpoint, "a", "en", null)).searchParams.has("lat")).toBe(false);
  });

  it("reads a schema-conforming feature collection", () => {
    expect(new Ajv({ strict: false }).validate(fixture.replySchema, reply)).toBe(true);
    expect(parsePhotonReply(reply)).toEqual(fixture.places);
    expect(parsePhotonReply({ message: "no" })).toBeNull();
  });

  it("answers places, and a bilingual-ready failure for every refusal", async () => {
    const fetch = vi.fn(async () => json(reply));
    expect(await ask(createPhotonGeocoder({ fetch }))).toEqual({ places: fixture.places });
    expect(fetch).toHaveBeenCalledWith("https://photon.komoot.io/api/?q=Bern&limit=5&lang=en", expect.objectContaining({ credentials: "omit" }));
    expect(await ask(createPhotonGeocoder({ fetch: async () => json({}, 429) }))).toEqual({ failure: "rateLimited" });
    expect(await ask(createPhotonGeocoder({ fetch: async () => json({}, 500) }))).toEqual({ failure: "unavailable" });
    expect(await ask(createPhotonGeocoder({ fetch: async () => new Response("<html>") }))).toEqual({ failure: "unavailable" });
    expect(await ask(createPhotonGeocoder({ fetch: async () => { throw new TypeError("network"); } }))).toEqual({ failure: "unavailable" });
    const unsent = vi.fn();
    expect(await ask(createPhotonGeocoder({ fetch: unsent, online: () => false }))).toEqual({ failure: "offline" });
    expect(unsent).not.toHaveBeenCalled();
  });

  it("gives up after its deadline and stops when the caller aborts", async () => {
    vi.useFakeTimers();
    const hanging = (_url: string, init: RequestInit) => new Promise<Response>((_, reject) => init.signal!.addEventListener("abort", () => reject(new DOMException("aborted", "AbortError"))));
    const late = ask(createPhotonGeocoder({ fetch: hanging, timeoutMs: 50 }));
    await vi.advanceTimersByTimeAsync(50);
    expect(await late).toEqual({ failure: "timeout" });
    const controller = new AbortController();
    const stopped = ask(createPhotonGeocoder({ fetch: hanging }), controller.signal);
    controller.abort();
    await expect(stopped).rejects.toThrow();
  });
});

describe("framing an extent", () => {
  it("spans the box like d3-geo's Mercator, also across the antimeridian", () => {
    const projection = geoMercator().scale(1 / Math.PI).translate([0, 0]);
    for (const [west, south, east, north] of fixture.extents) {
      const [left, bottom] = projection([west, south])!;
      const [right, top] = projection([east, north])!;
      const framing = mapExtentFraming([west, south, east, north]);
      expect(framing.span[0]).toBeCloseTo(right - left + (right < left ? 2 : 0), 9);
      expect(framing.span[1]).toBeCloseTo(bottom - top, 9);
      expect(framing.y, "the camera axis points down, like the d3 projection").toBeCloseTo((top + bottom) / 2, 9);
      expect(Math.abs(framing.x)).toBeLessThanOrEqual(1);
    }
  });
});

describe("online entry of the place finder", () => {
  const places = [{ id: "bernina", kind: "position", captions: ["Bernina"] }];

  it.each([
    { language: "en" as const, name: "Search places", entry: "Search online for “Bern”", note: "Photon (komoot.io)", busy: "Searching online…", limited: "The search service is busy. Try again in a moment." },
    { language: "de" as const, name: "Ort suchen", entry: "Online nach „Bern“ suchen", note: "Photon (komoot.io)", busy: "Online-Suche läuft …", limited: "Der Suchdienst ist ausgelastet. Bitte gleich noch einmal versuchen." },
  ])("sends nothing until chosen, lists results and reports refusals ($language)", async ({ language, name, entry, note, busy, limited }) => {
    const i18n = createShellI18nInstance(language);
    let answer: (response: Response) => void = () => {};
    const fetch = vi.fn((_url: string, _init: RequestInit) => new Promise<Response>((resolve) => { answer = resolve; }));
    const onPick = vi.fn();
    const onLocate = vi.fn();
    const view = render(
      <UiI18nProvider instance={i18n}>
        <MapPlaceFinder places={places} geocoder={createPhotonGeocoder({ fetch })} viewCentre={() => [7.4, 46.9]} onPick={onPick} onLocate={onLocate} />
      </UiI18nProvider>,
    );
    const input = view.getByRole("combobox", { name }) as HTMLInputElement;
    const options = () => [...view.container.querySelectorAll<HTMLElement>('[role="option"]')];
    const settle = async () => { await act(async () => { await new Promise((resolve) => setTimeout(resolve, 0)); }); };
    fireEvent.change(input, { target: { value: "Bern" } });
    expect(options().map((option) => option.dataset.mapPlaceEntry)).toEqual(["own", "online"]);
    expect(options()[1]!.textContent).toContain(entry);
    expect(options()[1]!.textContent).toContain(note);
    fireEvent.change(input, { target: { value: "Bern " } });
    expect(fetch).not.toHaveBeenCalled();
    fireEvent.keyDown(input, { key: "ArrowDown" });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(fetch).toHaveBeenCalledTimes(1);
    expect(fetch.mock.calls[0]![0]).toBe(`https://photon.komoot.io/api/?q=Bern&limit=5&lang=${language}&lat=47&lon=7`);
    expect(view.getByRole("status").textContent).toBe(busy);
    fireEvent.keyDown(input, { key: "Escape" });
    expect(fetch.mock.calls[0]![1].signal!.aborted).toBe(true);
    fireEvent.click(options()[1]!);
    await act(async () => answer(json({}, 429)));
    await settle();
    expect(view.getByRole("status").textContent).toBe(limited);
    fireEvent.click(options()[1]!);
    await act(async () => answer(json(reply)));
    await settle();
    expect(options().map((option) => option.dataset.mapPlaceEntry)).toEqual(["result", "result"]);
    fireEvent.keyDown(input, { key: "Enter" });
    expect(onLocate).toHaveBeenCalledWith({ label: "Bern", at: [7.4514, 46.9482], extent: fixture.places[0]!.extent });
    expect(onPick).not.toHaveBeenCalled();
    cleanup();
    disposeShellI18nInstance(i18n);
  });

  it("never preselects the online entry and offers typed coordinates first", () => {
    const i18n = createShellI18nInstance("en");
    const fetch = vi.fn();
    const onLocate = vi.fn();
    const view = render(<UiI18nProvider instance={i18n}><MapPlaceFinder places={places} geocoder={createPhotonGeocoder({ fetch })} onPick={vi.fn()} onLocate={onLocate} /></UiI18nProvider>);
    const input = view.getByRole("combobox");
    fireEvent.change(input, { target: { value: "Thun" } });
    expect(input.hasAttribute("aria-activedescendant")).toBe(false);
    fireEvent.keyDown(input, { key: "Enter" });
    expect(fetch).not.toHaveBeenCalled();
    fireEvent.change(input, { target: { value: "46.95, 7.44" } });
    expect([...view.container.querySelectorAll<HTMLElement>('[role="option"]')].map((option) => option.dataset.mapPlaceEntry)).toEqual(["coordinates"]);
    fireEvent.keyDown(input, { key: "Enter" });
    expect(onLocate).toHaveBeenCalledWith(expect.objectContaining({ at: [7.44, 46.95], extent: null }));
    expect(fetch).not.toHaveBeenCalled();
    cleanup();
    disposeShellI18nInstance(i18n);
  });
});
