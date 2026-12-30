/** ☀️ Solar position and civil time at a site. Angles follow NOAA solar equations, clockwise from true north. */
import type { CivilCalendar } from "../../../🧬️schema/🌍️climate/🟦️.ts";
import { toNeutral } from "../../🧊️volume/🧭️frame/🟦️.ts";

export type CivilTime = CivilCalendar & { readonly minute: number };

/** 🕰️ The instants of a civil time in an IANA zone, in chronological order; gaps have none. */
export function civilInstants(civil: CivilTime, zone: string): readonly Date[] {
  const target = Date.UTC(civil.year, civil.month - 1, civil.day, civil.hour, civil.minute);
  const format = new Intl.DateTimeFormat("en-GB", { timeZone: zone, year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
  const local = (ms: number): number => {
    const parts = Object.fromEntries(format.formatToParts(ms).map(({ type, value }) => [type, Number(value)]));
    return Date.UTC(parts.year!, parts.month! - 1, parts.day!, parts.hour!, parts.minute!);
  };
  const candidates = new Set<number>();
  for (const delta of [-86400000, 0, 86400000]) {
    const guess = target - (local(target + delta) - (target + delta));
    if (local(guess) === target) candidates.add(guess);
  }
  return [...candidates].sort((a, b) => a - b).map((value) => new Date(value));
}

/** 🕰️ Resolves a civil time; gaps return null and repeated hours default to their earlier occurrence. */
export function civilInstant(civil: CivilTime, zone: string): Date | null {
  const instants = civilInstants(civil, zone);
  return instants[civil.occurrence === "later" ? instants.length - 1 : 0] ?? null;
}

/** 🏡️ Resolve the sun at a house's selected civil hour in its geographic and model coordinates. */
export function houseSun(site: { readonly timeZone: string; readonly latitude: number; readonly longitude: number; readonly northAzimuth?: number }, calendar: CivilCalendar): ReturnType<typeof solarPosition> | null {
  const instant = civilInstant({ ...calendar, minute: 0 }, site.timeZone);
  return instant === null ? null : solarPosition(instant, site.latitude, site.longitude, site.northAzimuth);
}

type SkyColor = readonly [number, number, number];

const NIGHT_SKY: SkyColor = [0.055, 0.075, 0.13];
const TWILIGHT_SKY: SkyColor = [0.58, 0.51, 0.57];
const CLEAR_SKY: SkyColor = [0.76, 0.85, 0.91];
const OVERCAST_SKY: SkyColor = [0.76, 0.79, 0.82];

const mixSky = (from: SkyColor, to: SkyColor, share: number): SkyColor => [
  from[0] + (to[0] - from[0]) * share, from[1] + (to[1] - from[1]) * share, from[2] + (to[2] - from[2]) * share,
];

/** 💡️ World-space light and normalized sRGB sky color for a house outlook. */
export type HouseLighting = { readonly sky: SkyColor; readonly mode: "world"; readonly direction: [number, number, number]; readonly intensity: number; readonly ambient: number; readonly shadows: boolean };

/** 🌥️ Maps solar altitude and cloud cover to the model light and sky. */
export function houseLighting(sun: { readonly elevation: number; readonly direction: [number, number, number] } | null, cloud: number): HouseLighting {
  if (sun === null) return { sky: NIGHT_SKY, mode: "world", direction: [0, 1, 0], intensity: 0, ambient: 0.15, shadows: false };
  const daylight = Math.max(0, Math.min(1, (sun.elevation + 3) / 9));
  const direct = Math.max(0, Math.min(1, sun.elevation / 6));
  const cover = Math.max(0, Math.min(1, cloud));
  const sky = sun.elevation < -3
    ? mixSky(NIGHT_SKY, TWILIGHT_SKY, Math.max(0, (sun.elevation + 15) / 12))
    : mixSky(TWILIGHT_SKY, mixSky(CLEAR_SKY, OVERCAST_SKY, cover), Math.min(1, (sun.elevation + 3) / 11));
  return { sky, mode: "world", direction: [...toNeutral(sun.direction)], intensity: direct * (0.85 - 0.65 * cover), ambient: 0.15 + daylight * (0.55 + cover * 0.2), shadows: direct > 0 && cover < 0.95 };
}

/** 🌞️ Returns geometric elevation, azimuth and the model-space direction toward the sun. */
export function solarPosition(instant: Date, latitude: number, longitude: number, northAzimuth = 0): { readonly elevation: number; readonly azimuth: number; readonly direction: [number, number, number] } {
  const rad = Math.PI / 180, deg = 180 / Math.PI;
  const jd = instant.getTime() / 86400000 + 2440587.5;
  const t = (jd - 2451545) / 36525;
  const l = ((280.46646 + t * (36000.76983 + t * 0.0003032)) % 360 + 360) % 360;
  const m = (357.52911 + t * (35999.05029 - 0.0001537 * t)) * rad;
  const e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
  const c = Math.sin(m) * (1.914602 - t * (0.004817 + 0.000014 * t)) + Math.sin(2 * m) * (0.019993 - 0.000101 * t) + Math.sin(3 * m) * 0.000289;
  const omega = (125.04 - 1934.136 * t) * rad;
  const lambda = (l + c - 0.00569 - 0.00478 * Math.sin(omega)) * rad;
  const obliquity = (23 + (26 + (21.448 - t * (46.815 + t * (0.00059 - t * 0.001813))) / 60) / 60 + 0.00256 * Math.cos(omega)) * rad;
  const declination = Math.asin(Math.sin(obliquity) * Math.sin(lambda));
  const y = Math.tan(obliquity / 2) ** 2;
  const equation = 4 * deg * (y * Math.sin(2 * l * rad) - 2 * e * Math.sin(m) + 4 * e * y * Math.sin(m) * Math.cos(2 * l * rad) - 0.5 * y * y * Math.sin(4 * l * rad) - 1.25 * e * e * Math.sin(2 * m));
  const minutes = ((instant.getTime() % 86400000) + 86400000) % 86400000 / 60000;
  const hourAngle = ((((minutes + equation + 4 * longitude) % 1440) + 1440) % 1440 / 4 - 180) * rad;
  const lat = latitude * rad;
  const elevation = Math.asin(Math.sin(lat) * Math.sin(declination) + Math.cos(lat) * Math.cos(declination) * Math.cos(hourAngle));
  const azimuth = (Math.atan2(Math.sin(hourAngle), Math.cos(hourAngle) * Math.sin(lat) - Math.tan(declination) * Math.cos(lat)) * deg + 180) % 360;
  const relative = (azimuth - northAzimuth) * rad;
  return { elevation: elevation * deg, azimuth, direction: [Math.sin(relative) * Math.cos(elevation), Math.sin(elevation), -Math.cos(relative) * Math.cos(elevation)] };
}
