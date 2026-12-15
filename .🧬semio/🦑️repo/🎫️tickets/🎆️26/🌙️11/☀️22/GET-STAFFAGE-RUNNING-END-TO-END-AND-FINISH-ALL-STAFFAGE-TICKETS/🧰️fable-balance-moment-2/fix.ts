/** 🖋️ Applies the fix of an asset (`./fixes/<asset id>.ts`: a function that edits the parsed asset in place: clip keys, contact spans, phases, events, joint limits, texts) and writes the result as a candidate that keeps every untouched byte of the catalog file. The candidate goes to `../🗑️generated/fable-balance-moment-2/landed/<asset id>.json`; `--write` also lands it on the catalog file when the rule fails in no clip at more instants than before, `validateAsset` reports nothing new and the live file did not change meanwhile.
 *
 * `bun fix.ts --asset <id> [--samples 9] [--from <asset json>] [--write] [--force]`: `--from` applies the fix to another state of the asset (the file before an earlier fix of this lane) and lands the difference to the live file.
 *
 * @see ../🧰️fable-balance-moment/declare.ts — `textEdits`, `applyEdits`
 * @see ../🧰️fable-balance-moment/body.ts — `failures`, the instants the rule refuses */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { failures } from "../🧰️fable-balance-moment/body.ts";
import { applyEdits, textEdits } from "../🧰️fable-balance-moment/declare.ts";

/** 🔧️ The fix of one asset: edits the parsed asset in place and may print what it measured. */
export type Fix = (asset: Asset, say: (line: string) => void) => void | Promise<void>;

const failing = (asset: Asset, samples: number): Map<string, number> => new Map(asset.clips.map((clip) => [clip.id, failures(asset, clip, samples).length]));

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, samples: { type: "string", default: "9" }, write: { type: "boolean", default: false }, from: { type: "string" }, force: { type: "boolean", default: false } } });
  const path = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const text = readFileSync(path, "utf8"), document = JSON.parse(text) as AssetDocument, next = values.from ? (JSON.parse(readFileSync(values.from, "utf8")) as AssetDocument) : structuredClone(document);
  await ((await import(`./fixes/${values.asset}.ts`)) as { default: Fix }).default(next.asset, (line) => console.log(line));
  const unit = /^\{\n( +)"/.exec(text)?.[1]!.length ?? 0, edits = textEdits(text, unit, document, next, []);
  const out = applyEdits(text, edits, next);
  const before = failing(document.asset, Number(values.samples)), after = failing(next.asset, Number(values.samples));
  for (const [clip, count] of after) if (count || before.get(clip)) console.log(`${count ? "✗" : "✓"} ${values.asset} ${clip}: failing ${before.get(clip)} → ${count}`);
  const issues = validateAsset(next.asset), known = new Set(validateAsset(document.asset).map((issue) => JSON.stringify(issue)));
  const fresh = issues.filter((issue) => !known.has(JSON.stringify(issue)));
  for (const issue of fresh.slice(0, 12)) console.log(`  new issue: ${JSON.stringify(issue).slice(0, 400)}`);
  const left = [...after.values()].reduce((sum, count) => sum + count, 0), worse = [...after].filter(([clip, count]) => count > (before.get(clip) ?? 0)).length;
  console.log(`${values.asset}: ${edits.length} text edit(s), ${out.length - text.length} characters more, rule failing ${left}, worse clips ${worse}, ${fresh.length} new issue(s)`);
  const candidate = resolve(import.meta.dir, `../🗑️generated/fable-balance-moment-2/landed/${values.asset}.json`);
  if ((worse === 0 && fresh.length === 0) || values.force) {
    mkdirSync(dirname(candidate), { recursive: true });
    writeFileSync(candidate, out);
    console.log(`candidate ${candidate}`);
    if (values.write) {
      if (readFileSync(path, "utf8") !== text) throw new Error("the file changed while it was edited: run again");
      writeFileSync(path, out);
      console.log(`written ${path}`);
    }
  }
}
