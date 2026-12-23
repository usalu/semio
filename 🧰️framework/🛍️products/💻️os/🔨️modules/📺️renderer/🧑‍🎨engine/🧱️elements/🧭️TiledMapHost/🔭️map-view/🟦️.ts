/** 🔭️ TiledMapHost view: the web mercator screen projection of the map window, fitted from what the map session reports under two screen points. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";

export type MapScreenPoint = { readonly x: number; readonly y: number };
export type MapView = { readonly width: number; readonly height: number; readonly project: (at: MapLonLat) => MapScreenPoint; readonly unproject: (point: MapScreenPoint) => MapLonLat | null };

/** 📍️ A place read off the screen, to 1e-7 degrees; snapped and listed vertices keep their own digits. */
export const roundMapPlace = ([lon, lat]: MapLonLat): MapLonLat => [Math.round(lon * 1e7) / 1e7, Math.round(lat * 1e7) / 1e7];

const mercator = (lat: number): number => Math.log(Math.tan(Math.PI / 4 + (lat * Math.PI) / 360));

/** 🧭️ The view of a `width` by `height` window, `null` while the session reports no two places around its centre. */
export function mercatorView(unproject: MapView["unproject"], width: number, height: number): MapView | null {
  const origin = { x: width / 2, y: height / 2 };
  const from = unproject(origin);
  if (!from) return null;
  for (const [dx, dy] of [[64, 64], [-64, -64], [64, -64], [-64, 64], [4, 4], [-4, -4]]) {
    const to = unproject({ x: origin.x + dx, y: origin.y + dy });
    if (!to || to[0] === from[0] || to[1] === from[1]) continue;
    const scaleX = dx / (to[0] - from[0]);
    const scaleY = dy / (mercator(to[1]) - mercator(from[1]));
    return { width, height, unproject, project: ([lon, lat]) => ({ x: origin.x + (lon - from[0]) * scaleX, y: origin.y + (mercator(lat) - mercator(from[1])) * scaleY }) };
  }
  return null;
}
