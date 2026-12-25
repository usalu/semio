/** 📏️ TiledMapHost geodesy: the spherical length and area measures of the map editor, their texts and the scale bar step. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";

/** 🌍️ Mean earth radius (GRS80), the sphere lengths are measured on. */
const MEAN_EARTH_RADIUS_METRES = 6_371_008.8;
/** 🌐️ Equatorial earth radius (WGS84), the sphere of the Chamberlain-Duquette ring area. */
const EQUATORIAL_EARTH_RADIUS_METRES = 6_378_137;

const radians = (degrees: number): number => (degrees * Math.PI) / 180;

/** 📏️ Great-circle (haversine) length of a polyline. */
export function pathLengthMetres(points: readonly MapLonLat[]): number {
  return points.slice(1).reduce((sum, [lon, lat], index) => {
    const [fromLon, fromLat] = points[index];
    const chord = Math.sin(radians(lat - fromLat) / 2) ** 2 + Math.cos(radians(fromLat)) * Math.cos(radians(lat)) * Math.sin(radians(lon - fromLon) / 2) ** 2;
    return sum + 2 * MEAN_EARTH_RADIUS_METRES * Math.asin(Math.sqrt(chord));
  }, 0);
}

/** 🔲️ Unsigned spherical area (Chamberlain-Duquette) of an open ring; edges take the short way across the antimeridian. */
export function ringAreaSquareMetres(ring: readonly MapLonLat[]): number {
  const count = ring.length;
  if (count < 3) return 0;
  const sum = ring.reduce((total, [, lat], index) => {
    const span = ring[(index + 1) % count][0] - ring[(index + count - 1) % count][0];
    return total + radians(span > 180 ? span - 360 : span < -180 ? span + 360 : span) * Math.sin(radians(lat));
  }, 0);
  return Math.abs((sum * EQUATORIAL_EARTH_RADIUS_METRES ** 2) / 2);
}

const formats = new Map<string, Intl.NumberFormat>();
function number(value: number, locale: string, digits: number): string {
  const key = `${locale}/${digits}`;
  let format = formats.get(key);
  if (!format) formats.set(key, (format = new Intl.NumberFormat(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits, useGrouping: true })));
  return format.format(value);
}

/** 🧮️ Two decimals below a thousand, else none; thousands are grouped as `locale` writes them. */
const measure = (value: number, locale: string): string => number(value, locale, value < 1000 ? 2 : 0);

/** 🔤️ Whole metres below one kilometre, else kilometres. */
export function formatLength(metres: number, locale: string): string {
  return metres < 1000 ? `${number(metres, locale, 0)} m` : `${measure(metres / 1000, locale)} km`;
}

/** 🔠️ Whole square metres below one square kilometre, else square kilometres. */
export function formatArea(squareMetres: number, locale: string): string {
  return squareMetres < 1_000_000 ? `${number(squareMetres, locale, 0)} m²` : `${measure(squareMetres / 1_000_000, locale)} km²`;
}

/** 🧭️ Latitude then longitude with five decimals in `locale`, split by `;` where the comma is the decimal mark. */
export function formatCoordinate([lon, lat]: MapLonLat, locale: string): string {
  const number = new Intl.NumberFormat(locale, { useGrouping: false, minimumFractionDigits: 5, maximumFractionDigits: 5 });
  const latitude = number.format(lat);
  return `${latitude}${latitude.includes(",") ? ";" : ","} ${number.format(lon)}`;
}

/** 📐️ The longest 1, 2 or 5 times a power of ten metres that fits into `maxPx`, with its width and text. */
export function scaleBar(metresPerPixel: number, maxPx: number, locale: string): { metres: number; widthPx: number; text: string } | null {
  const reach = metresPerPixel * maxPx;
  if (!Number.isFinite(reach) || reach <= 0) return null;
  const power = 10 ** Math.floor(Math.log10(reach));
  const metres = [5, 2, 1].map((step) => step * power).find((step) => step <= reach) ?? power;
  const [value, unit, size] = metres >= 1000 ? [metres / 1000, "km", 1000] : [metres, "m", 1];
  return { metres, widthPx: metres / metresPerPixel, text: `${new Intl.NumberFormat(locale, { useGrouping: false, maximumFractionDigits: size === 1 ? 3 : 0 }).format(value)} ${unit}` };
}
