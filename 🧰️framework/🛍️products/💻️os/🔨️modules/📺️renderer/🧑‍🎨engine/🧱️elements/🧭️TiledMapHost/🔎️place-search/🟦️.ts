/** 🔎️ TiledMapHost place search: captions and ids compared without case and Latin diacritics, ranked exact, then prefix, then substring. The Rust `goTo` command follows the same neutral fixture. */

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
