/** 📍️ TiledMapHost location: the one-time reading of the viewer's own position, asked only on request. Nothing is stored. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";

/** 🎯️ Where the viewer is, to `accuracy` metres. */
export type MapPosition = { readonly at: MapLonLat; readonly accuracy: number };
export type MapLocationFailure = "denied" | "unavailable" | "timeout";
export type MapLocationReply = { readonly position: MapPosition } | { readonly failure: MapLocationFailure };

export const MAP_LOCATION_TIMEOUT_MS = 10_000;
const FAILURES: Readonly<Record<number, MapLocationFailure>> = { 1: "denied", 2: "unavailable", 3: "timeout" };

/** 🛰️ Asks `geolocation` once; a browser without one, or an insecure page, answers `unavailable`. */
export function locateMapViewer(geolocation: Pick<Geolocation, "getCurrentPosition"> | undefined = globalThis.navigator?.geolocation): Promise<MapLocationReply> {
  return new Promise((resolve) => {
    if (!geolocation) return resolve({ failure: "unavailable" });
    geolocation.getCurrentPosition(
      ({ coords }) => resolve({ position: { at: [coords.longitude, coords.latitude], accuracy: coords.accuracy } }),
      (error) => resolve({ failure: FAILURES[error.code] ?? "unavailable" }),
      { enableHighAccuracy: true, timeout: MAP_LOCATION_TIMEOUT_MS, maximumAge: 30_000 },
    );
  });
}
