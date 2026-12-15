/** 🖋️ Declares what a clip stands on: applies the fix of an asset (`./fixes/<asset id>.ts`, a function that edits the parsed asset: contact spans, phases, anchors, loads, keys, texts) and writes the catalog file with every untouched byte kept. The difference between the asset before and after is turned into the smallest text edits (a changed value is rewritten in place, a new member or array element is inserted where it stands), the result is proven to parse to the edited asset, and the file is only written when the moment rule fails at fewer instants than before and in no clip at more, `validateAsset` reports nothing new and the file did not change meanwhile. A file written on one line stays on one line.
 *
 * `bun declare.ts --asset <id> [--samples 9] [--write] [--out <file>]`
 *
 * @see ./body.ts — `failures`, the instants the rule refuses
 * @see ../🧰️fable-balance-a/splice.ts — `spanOf`, the scanner */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { spanOf } from "../🧰️fable-balance-a/splice.ts";
import { failures } from "./body.ts";

/** 🔧️ The fix of one asset: edits the parsed asset in place. */
export type Fix = (asset: Asset) => void;

/** ✂️ One text edit: the characters `[from, to)` become `text`; `order` keeps insertions at one place in sequence. */
type TextEdit = { readonly from: number; readonly to: number; readonly text: string; readonly order: number };

const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
const isObject = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const keyOf = (value: unknown): string => (isObject(value) && typeof value.id === "string" ? `id:${value.id}` : JSON.stringify(value));

function pairs(before: readonly string[], after: readonly string[]): number[] | null {
  const at: number[] = [];
  let next = 0;
  for (const key of before) {
    const found = after.indexOf(key, next);
    if (found < 0) return null;
    at.push(found);
    next = found + 1;
  }
  return at;
}

/** 🧮️ The text edits that turn the value at `path` from `before` into `after`. */
export function textEdits(text: string, unit: number, before: unknown, after: unknown, path: readonly (string | number)[], edits: TextEdit[] = []): TextEdit[] {
  if (same(before, after)) return edits;
  const lead = (depth: number): string => (unit ? `\n${" ".repeat(unit * depth)}` : "");
  const print = (value: unknown, depth: number): string => (unit ? JSON.stringify(value, null, unit).replaceAll("\n", lead(depth)) : JSON.stringify(value));
  const replace = (): TextEdit[] => {
    const [from, to] = spanOf(text, path);
    edits.push({ from, to, text: print(after, path.length), order: 0 });
    return edits;
  };
  const objects = isObject(before) && isObject(after), arrays = Array.isArray(before) && Array.isArray(after);
  if (!objects && !arrays) return replace();
  const was = objects ? Object.keys(before as object) : (before as unknown[]).map(keyOf), now = objects ? Object.keys(after as object) : (after as unknown[]).map(keyOf);
  const at = arrays && was.length === now.length ? was.map((_, index) => index) : pairs(was, now);
  if (at === null || was.length === 0) return replace();
  const step = (index: number): string | number => (objects ? was[index]! : index);
  const valueAt = (holder: unknown, index: number, names: readonly string[]): unknown => (objects ? (holder as Record<string, unknown>)[names[index]!] : (holder as unknown[])[index]);
  at.forEach((to, index) => textEdits(text, unit, valueAt(before, index, was), valueAt(after, to, now), [...path, step(index)], edits));
  const depth = path.length + 1, taken = new Set(at);
  const entry = (index: number): string => (objects ? `${JSON.stringify(now[index])}:${unit ? " " : ""}` : "") + print(valueAt(after, index, now), depth);
  const start = (index: number): number => {
    const [from] = spanOf(text, [...path, step(index)]);
    return objects ? text.lastIndexOf(JSON.stringify(was[index]), from) : from;
  };
  now.forEach((_, index) => {
    if (taken.has(index)) return;
    const previous = at.findLastIndex((to) => to < index);
    if (previous < 0) {
      const from = start(0);
      edits.push({ from, to: from, text: `${entry(index)},${lead(depth)}`, order: -edits.length - 1 });
    } else {
      const [, to] = spanOf(text, [...path, step(previous)]);
      edits.push({ from: to, to, text: `,${lead(depth)}${entry(index)}`, order: edits.length + 1 });
    }
  });
  return edits;
}

/** 🪡️ The text with the edits applied, proven to parse to `expected`. */
export function applyEdits(text: string, edits: readonly TextEdit[], expected: unknown): string {
  let out = text;
  for (const edit of [...edits].sort((a, b) => b.from - a.from || Number(b.to > b.from) - Number(a.to > a.from) || b.order - a.order)) out = out.slice(0, edit.from) + edit.text + out.slice(edit.to);
  if (!same(JSON.parse(out), expected)) throw new Error("the edited text does not parse to the edited document");
  return out;
}

const failing = (asset: Asset, samples: number): Map<string, number> => new Map(asset.clips.map((clip) => [clip.id, failures(asset, clip, samples).length]));

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, samples: { type: "string", default: "9" }, write: { type: "boolean", default: false }, out: { type: "string" } } });
  const path = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const text = readFileSync(path, "utf8"), document = JSON.parse(text) as AssetDocument, next = structuredClone(document);
  ((await import(`./fixes/${values.asset}.ts`)) as { default: Fix }).default(next.asset);
  const unit = /^\{\n( +)"/.exec(text)?.[1]!.length ?? 0, edits = textEdits(text, unit, document, next, []);
  const out = applyEdits(text, edits, next);
  const before = failing(document.asset, Number(values.samples)), after = failing(next.asset, Number(values.samples));
  for (const [clip, count] of after) if (count || before.get(clip)) console.log(`${count ? "✗" : "✓"} ${values.asset} ${clip}: failing ${before.get(clip)} → ${count}`);
  const issues = validateAsset(next.asset), known = new Set(validateAsset(document.asset).map((issue) => JSON.stringify(issue)));
  const fresh = issues.filter((issue) => !known.has(JSON.stringify(issue)));
  for (const issue of fresh.slice(0, 8)) console.log(`  new issue: ${JSON.stringify(issue).slice(0, 300)}`);
  const left = [...after.values()].reduce((sum, count) => sum + count, 0), was = [...before.values()].reduce((sum, count) => sum + count, 0), worse = [...after].filter(([clip, count]) => count > (before.get(clip) ?? 0)).length;
  console.log(`${values.asset}: ${edits.length} text edit(s), ${out.length - text.length} characters more, rule failing ${left}, ${fresh.length} new issue(s)`);
  if ((values.write || values.out) && left < was && worse === 0 && fresh.length === 0) {
    if (readFileSync(path, "utf8") !== text) throw new Error("the file changed while it was edited: run again");
    writeFileSync(values.out ?? path, out);
    console.log(`written ${values.out ?? path}`);
  }
}
