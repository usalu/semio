/** 🧭️ Moves an anchor and all its waypoints by one bounded ground translation. */
import type { Point, Route } from "../🟦️.ts";

type Ground = { readonly lengthM: number; readonly depthM: number };
type Geometry = Pick<Route, "xM" | "zM" | "path">;

/** 📐️ Bounds the translation as a whole so no one waypoint is squeezed against an edge. */
export function routeTranslation(route: Geometry, offset: Point, bounds: Ground): Point {
  let minX = route.xM, maxX = route.xM, minZ = route.zM, maxZ = route.zM;
  for (const point of route.path ?? []) {
    minX = Math.min(minX, point.xM);
    maxX = Math.max(maxX, point.xM);
    minZ = Math.min(minZ, point.zM);
    maxZ = Math.max(maxZ, point.zM);
  }
  return {
    xM: Math.max(-minX, Math.min(bounds.lengthM - maxX, offset.xM)),
    zM: Math.max(-bounds.depthM / 2 - minZ, Math.min(bounds.depthM / 2 - maxZ, offset.zM)),
  };
}

/** 🎚️ Moves the route toward the requested placement anchor. */
export function translateRoute(route: Geometry, destination: Partial<Point>, bounds: Ground): Geometry {
  const { xM: dx, zM: dz } = routeTranslation(route, { xM: (destination.xM ?? route.xM) - route.xM, zM: (destination.zM ?? route.zM) - route.zM }, bounds);
  const path = route.path === undefined || (dx === 0 && dz === 0) ? route.path : route.path.map((point) => ({ xM: point.xM + dx, zM: point.zM + dz }));
  return { xM: route.xM + dx, zM: route.zM + dz, ...(path === undefined ? {} : { path }) };
}
