/** 🗣️ Documents in some of their languages: every text of a document is `{ en, de }`, and these reduce a document to the languages asked for, merge documents of other languages back into it, and tell which languages it holds. They know nothing of what the document is, so whatever fetches a document in pieces and whatever decides with it can share them without sharing anything else.
 *
 * @see ../🗜️material/🟦️.ts — the quiz material cut with them
 * @see ../../🎯️targets/⚛️react/🔨️modules/🫡️deputy/🟦️.ts — the deputy that merges bodies as they arrive */

type Json = null | boolean | number | string | readonly Json[] | { readonly [key: string]: Json };

function isText(value: Json, locales: readonly string[]): value is { readonly [key: string]: string } {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const keys = Object.keys(value);
  return keys.length > 0 && keys.every((key) => locales.includes(key)) && Object.values(value).every((text) => typeof text === "string");
}

/** ✂️ `value` with every text `{ en, de }` reduced to the keys of `keep`; whatever is not such a text stays as it is. A text without any of them stays whole, so nothing is ever left empty. */
export function monolingual<T>(value: T, keep: readonly string[], locales: readonly string[]): T {
  const reduce = (node: Json): Json => {
    if (Array.isArray(node)) return node.map(reduce);
    if (typeof node !== "object" || node === null) return node;
    if (isText(node, locales)) {
      const kept = Object.entries(node).filter(([locale]) => keep.includes(locale));
      return Object.fromEntries(kept.length > 0 ? kept : Object.entries(node));
    }
    return Object.fromEntries(Object.entries(node).map(([key, child]) => [key, reduce(child)]));
  };
  return reduce(value as Json) as T;
}

/** ➕️ `base` with the languages `extra` holds that it lacks, text by text; both are the same document in different languages, so everything else is as in `base`. */
export function mergeLocales<T>(base: T, extra: T, locales: readonly string[]): T {
  const merge = (left: Json, right: Json): Json => {
    if (Array.isArray(left) && Array.isArray(right)) return left.map((child, index) => merge(child, right[index] ?? null));
    if (typeof left !== "object" || left === null || typeof right !== "object" || right === null || Array.isArray(left) || Array.isArray(right)) return left;
    if (isText(left, locales) && isText(right, locales)) return { ...right, ...left };
    const other = right as { readonly [key: string]: Json };
    return Object.fromEntries(Object.entries(left).map(([key, child]) => [key, key in other ? merge(child, other[key]!) : child]));
  };
  return merge(base as Json, extra as Json) as T;
}

/** 🗣️ The languages every text of `value` holds at least. */
export function localesHeld(value: unknown, locales: readonly string[]): readonly string[] {
  let held = [...locales];
  const walk = (node: Json): void => {
    if (Array.isArray(node)) return node.forEach(walk);
    if (typeof node !== "object" || node === null) return;
    if (isText(node, locales)) held = held.filter((locale) => locale in node);
    else Object.values(node).forEach(walk);
  };
  walk(value as Json);
  return held;
}
