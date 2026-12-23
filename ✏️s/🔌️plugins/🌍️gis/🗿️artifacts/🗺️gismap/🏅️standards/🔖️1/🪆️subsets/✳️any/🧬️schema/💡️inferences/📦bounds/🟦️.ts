/** 📦 `bounds` — one named inference: geographic bounding box across every feature. Twin of `📦bounds/🦀️.rs`: only the
 * `lon`/`lat` pair, `points`, `ring` and `holes` entries count, extra ordinates are ignored and `lonMin > lonMax` marks a
 * box crossing the antimeridian (RFC 7946 §5.2). */
import { binary64Value } from "@semio-tech/framework/value/ieee754";
import type { GisMapFeature, GisMapValue } from "../../📍️feature/🟦️.ts";
import type { GisMapBounds } from "../🟦️.ts";

export type { GisMapBounds };

type Arc = readonly [start: number, end: number];
type Position = readonly [lon: number, lat: number];

const member = (value: GisMapValue, name: string): GisMapValue | undefined => (value.kind === "object" ? value.members.find((entry) => entry.name === name)?.value : undefined);
const items = (value: GisMapValue | undefined): readonly GisMapValue[] => (value?.kind === "array" ? value.items : []);
const number = (value: GisMapValue | undefined): number => (value?.kind === "float" ? binary64Value(value.value) : value?.kind === "unsigned" || value?.kind === "signed" ? Number(value.value) : Number.NaN);
const position = (lon: GisMapValue | undefined, lat: GisMapValue | undefined): Position | null => {
  const point = [number(lon), number(lat)] as const;
  return Math.abs(point[0]) <= 180 && Math.abs(point[1]) <= 90 ? [point[0] + 0, point[1]] : null;
};

/** 📦️ Bounding box of the whole map, or `null` when no feature carries geometry. */
export function gisMapBounds(snapshot: { readonly positions: readonly GisMapFeature[]; readonly routes: readonly GisMapFeature[]; readonly regions: readonly GisMapFeature[] }): GisMapBounds | null {
  const arcs: Arc[] = [];
  let latMin = Infinity;
  let latMax = -Infinity;
  const vertex = ([lon, lat]: Position): void => {
    arcs.push([lon, lon]);
    latMin = Math.min(latMin, lat);
    latMax = Math.max(latMax, lat);
  };
  const edge = (from: number, to: number): void => {
    const west = Math.min(from, to);
    const east = Math.max(from, to);
    if (east - west >= 360) arcs.push([-180, 180]);
    else if (east - west > 180) arcs.push([east, 180], [-180, west]);
    else arcs.push([west, east]);
  };
  const path = (value: GisMapValue | undefined, closed: boolean): void => {
    const vertices = items(value).map((entry) => position(items(entry)[0], items(entry)[1])).filter((point) => point !== null);
    if (vertices.length === 0) return;
    vertices.forEach((point, index) => {
      vertex(point);
      if (index > 0) edge(vertices[index - 1]![0], point[0]);
    });
    if (closed) edge(vertices.at(-1)![0], vertices[0]![0]);
  };
  for (const [region, features] of [[false, snapshot.positions], [false, snapshot.routes], [true, snapshot.regions]] as const)
    for (const { data } of features) {
      const point = position(member(data, "lon"), member(data, "lat"));
      if (point) vertex(point);
      path(member(data, "points"), region);
      path(member(data, "ring"), true);
      for (const hole of items(member(data, "holes"))) path(hole, true);
    }
  if (arcs.length === 0) return null;
  arcs.sort((left, right) => left[0] - right[0]);
  const west = arcs[0]![0];
  let east = arcs[0]![1];
  let widest: { gap: number; start: number; end: number } | undefined;
  for (const [start, end] of arcs) {
    if (start > east && (!widest || start - east > widest.gap)) widest = { gap: start - east, start, end: east };
    east = Math.max(east, end);
  }
  const crossing = widest && widest.gap > west + 360 - east;
  return { lonMin: crossing ? widest!.start : west, lonMax: crossing ? widest!.end : east, latMin, latMax };
}
