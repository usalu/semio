/** 🔎️ TiledMapHost place search: captions and ids compared without case and Latin diacritics, ranked exact, then prefix, then substring. The Rust `goTo` command follows the same neutral fixture. Coordinates typed as text are read here too. */
import type { MapLonLat } from "../📐️map-parsing/🟦️.ts";

/** 🏷️ One searchable place. */
export type MapPlace = { readonly id: string; readonly captions: readonly string[] };

const LATIN_LETTERS: Readonly<Record<string, string>> = { ß: "ss", æ: "ae", œ: "oe", ø: "o", đ: "d", ð: "d", ħ: "h", ı: "i", ł: "l", þ: "th", ŧ: "t" };

/** 🔡️ The form two texts are compared in: trimmed, lower case, without Latin diacritics. */
export function foldPlaceText(text: string): string {
  return text
    .trim()
    .toLowerCase()
    .normalize("NFD")
    .replace(/(\p{Script=Latin})[\u0300-\u036f]+/gu, "$1")
    .replace(/[ßæœøđðħıłþŧ]/g, (letter) => LATIN_LETTERS[letter]!)
    .normalize("NFC");
}

const compare = (left: string, right: string): number => (left < right ? -1 : left > right ? 1 : 0);

/** 🥇️ The places `query` names, best first; equal ranks are ordered by folded caption, then id. */
export function rankPlaces<T extends MapPlace>(query: string, places: readonly T[]): readonly T[] {
  const wanted = foldPlaceText(query);
  if (wanted === "") return [];
  return places
    .flatMap((place) => {
      const texts = [place.id, ...place.captions].map(foldPlaceText);
      const tier = texts.includes(wanted) ? 0 : texts.some((text) => text.startsWith(wanted)) ? 1 : texts.some((text) => text.includes(wanted)) ? 2 : undefined;
      return tier === undefined ? [] : [{ place, tier, caption: texts[1] ?? texts[0]! }];
    })
    .sort((left, right) => left.tier - right.tier || compare(left.caption, right.caption) || compare(left.place.id, right.place.id))
    .map(({ place }) => place);
}

const NUMBER = String.raw`\d+(?:[.,]\d+)?`;
const ANGLE = String.raw`([+-]?${NUMBER})(?:\s*°(?:\s*(${NUMBER})\s*'(?:\s*(${NUMBER})\s*(?:"|''))?)?)?`;
const HEMISPHERE_FIRST = new RegExp(String.raw`^([NSEWO])\s*${ANGLE}(?:\s*[,;/]\s*|\s*)([NSEWO])\s*${ANGLE}$`, "u");
const HEMISPHERE_LAST = new RegExp(String.raw`^${ANGLE}\s*([NSEWO])(?:\s*[,;/]\s*|\s*)${ANGLE}\s*([NSEWO])$`, "u");
const BARE = new RegExp(String.raw`^${ANGLE}(?:\s*[,;/]\s*|\s+)${ANGLE}$`, "u");

type Axis = { readonly latitude: boolean | null; readonly value: number };

function readAxis(letter: string | undefined, degrees: string, minutes: string | undefined, seconds: string | undefined): Axis | null {
  const number = (text: string): number => Number(text.replace(",", "."));
  if (letter && /^[+-]/u.test(degrees)) return null;
  if (minutes !== undefined && (/[.,]/u.test(degrees) || number(minutes) >= 60)) return null;
  if (seconds !== undefined && (/[.,]/u.test(minutes!) || number(seconds) >= 60)) return null;
  const size = Math.abs(number(degrees)) + number(minutes ?? "0") / 60 + number(seconds ?? "0") / 3600;
  const negative = letter ? letter === "S" || letter === "W" : degrees.startsWith("-");
  return { latitude: letter ? letter === "N" || letter === "S" : null, value: negative ? -size : size };
}

/** 🌐️ The `[lon, lat]` a text names as coordinates, `null` for any other text. Without hemisphere letters latitude comes first;
 * a comma is a decimal mark only where no point is used and a semicolon or a space separates the two. */
export function parseMapCoordinates(text: string): MapLonLat | null {
  let source = text.trim().toUpperCase().replace(/[′’‘]/gu, "'").replace(/[″”“]/gu, '"').replace(/º/gu, "°");
  if (source.length > 80) return null;
  if (!source.includes(".") && (source.includes(";") || /^[^,]*\d,\d[^,]*\s[^,]*\d,\d[^,]*$/u.test(source))) source = source.replace(/(\d),(\d)/gu, "$1.$2");
  else source = source.replace(/,/gu, ";");
  const first = HEMISPHERE_FIRST.exec(source);
  const last = first ? null : HEMISPHERE_LAST.exec(source);
  const bare = first || last ? null : BARE.exec(source);
  const axes = first
    ? [readAxis(first[1], first[2]!, first[3], first[4]), readAxis(first[5], first[6]!, first[7], first[8])]
    : last
      ? [readAxis(last[4], last[1]!, last[2], last[3]), readAxis(last[8], last[5]!, last[6], last[7])]
      : bare
        ? [readAxis(undefined, bare[1]!, bare[2], bare[3]), readAxis(undefined, bare[4]!, bare[5], bare[6])]
        : null;
  const [a, b] = axes ?? [];
  if (!a || !b || (a.latitude !== null && a.latitude === b.latitude)) return null;
  const [lat, lon] = a.latitude === false ? [b.value, a.value] : [a.value, b.value];
  return Math.abs(lat) <= 90 && Math.abs(lon) <= 180 ? [lon, lat] : null;
}
