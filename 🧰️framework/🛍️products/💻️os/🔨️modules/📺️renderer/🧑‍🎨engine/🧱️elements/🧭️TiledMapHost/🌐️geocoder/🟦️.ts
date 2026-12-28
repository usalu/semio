/** 🌐️ TiledMapHost geocoder: the one interface online place search goes through, and its Photon implementation. A query leaves the browser only through `search`. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";
import { MAP_GEOCODER_SOURCE } from "../🧾️map-attribution/🟦️.tsx";
import { readBoundedBody } from "../🗃️tile-cache/🟦️.ts";

/** 🗺️ A `[west, south, east, north]` box in degrees. */
export type MapExtent = readonly [number, number, number, number];
/** 📍️ One place a geocoder answers. */
export type MapGeocoderPlace = { readonly id: string; readonly name: string; readonly detail: string; readonly at: MapLonLat; readonly extent: MapExtent | null };
export type MapGeocoderFailure = "offline" | "rateLimited" | "timeout" | "unavailable";
export type MapGeocoderReply = { readonly places: readonly MapGeocoderPlace[] } | { readonly failure: MapGeocoderFailure };
export type MapGeocoderRequest = { readonly language: string; readonly near: MapLonLat | null; readonly signal: AbortSignal };
/** 🔌️ `service` is the name shown before anything is sent. */
export type MapGeocoder = { readonly service: string; readonly search: (query: string, request: MapGeocoderRequest) => Promise<MapGeocoderReply> };

export const MAP_GEOCODER_LIMIT = 5;
export const MAP_GEOCODER_TIMEOUT_MS = 8_000;
const MAX_REPLY_BYTES = 256 * 1024;

/** 🔗️ The request URL: the query, the result limit, the language and the view centre rounded to whole degrees. */
export function photonRequestUrl(endpoint: string, query: string, language: string, near: MapLonLat | null): string {
  const url = new URL(endpoint);
  url.searchParams.set("q", query);
  url.searchParams.set("limit", String(MAP_GEOCODER_LIMIT));
  for (const spoken of ["de", "en"]) if (language.startsWith(spoken)) url.searchParams.set("lang", spoken);
  if (near) {
    url.searchParams.set("lat", String(Math.round(near[1]) || 0));
    url.searchParams.set("lon", String(Math.round(near[0]) || 0));
  }
  return url.href;
}

const isLonLat = (lon: unknown, lat: unknown): boolean => typeof lon === "number" && typeof lat === "number" && Math.abs(lon) <= 180 && Math.abs(lat) <= 90;

/** 📖️ The places of a Photon GeoJSON reply; entries without a name or a point are left out, `null` for anything but a feature collection. */
export function parsePhotonReply(body: unknown): readonly MapGeocoderPlace[] | null {
  const features = (body as { features?: unknown } | null)?.features;
  if (!Array.isArray(features)) return null;
  return features.slice(0, MAP_GEOCODER_LIMIT).flatMap((feature, index) => {
    const { geometry, properties } = (feature ?? {}) as { geometry?: { coordinates?: unknown[] }; properties?: Record<string, unknown> };
    const [lon, lat] = geometry?.coordinates ?? [];
    const text = (key: string): string => (typeof properties?.[key] === "string" ? (properties[key] as string) : "");
    const street = [text("street"), text("housenumber")].filter(Boolean).join(" ");
    const name = text("name") || street || text("city");
    if (!name || !isLonLat(lon, lat)) return [];
    const detail = [...new Set([street, text("city"), text("county"), text("state"), text("country")])].filter((part) => part && part !== name).join(", ");
    const [west, north, east, south] = Array.isArray(properties?.extent) ? properties.extent : [];
    const extent: MapExtent | null = isLonLat(west, south) && isLonLat(east, north) ? [west as number, south as number, east as number, north as number] : null;
    return [{ id: `${index}/${text("osm_type")}${String(properties?.osm_id ?? "")}`, name, detail, at: [lon as number, lat as number] as const, extent }];
  });
}

export type PhotonGeocoderOptions = {
  readonly endpoint?: string;
  readonly fetch?: (url: string, init: RequestInit) => Promise<Response>;
  readonly online?: () => boolean;
  readonly timeoutMs?: number;
};

/** 🛰️ Photon by komoot. An abort by the caller rejects; every other failure is a reply. */
export function createPhotonGeocoder({ endpoint = MAP_GEOCODER_SOURCE.endpoint, fetch: request = (url, init) => fetch(url, init), online = () => globalThis.navigator?.onLine !== false, timeoutMs = MAP_GEOCODER_TIMEOUT_MS }: PhotonGeocoderOptions = {}): MapGeocoder {
  return {
    service: MAP_GEOCODER_SOURCE.name,
    search: async (query, { language, near, signal }) => {
      signal.throwIfAborted();
      if (!online()) return { failure: "offline" };
      const controller = new AbortController();
      const abort = (): void => controller.abort();
      signal.addEventListener("abort", abort, { once: true });
      let timedOut = false;
      const deadline = setTimeout(() => {
        timedOut = true;
        abort();
      }, timeoutMs);
      try {
        const response = await request(photonRequestUrl(endpoint, query, language, near), { signal: controller.signal, credentials: "omit" });
        if (!response.ok) return { failure: response.status === 429 ? "rateLimited" : "unavailable" };
        const body = await readBoundedBody(response, MAX_REPLY_BYTES);
        signal.throwIfAborted();
        const places = body && parsePhotonReply(JSON.parse(new TextDecoder().decode(body)));
        return places ? { places } : { failure: "unavailable" };
      } catch (error) {
        if (signal.aborted) throw error;
        return { failure: timedOut ? "timeout" : online() ? "unavailable" : "offline" };
      } finally {
        clearTimeout(deadline);
        signal.removeEventListener("abort", abort);
      }
    },
  };
}
