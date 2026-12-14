/** Whole against split verdicts of one asset: bun split-proof.ts <asset-id> <targetSeconds> <out.json> [broken]; the findings of the whole asset and the union of the findings of the units of the split asset (target forces the split) */
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import budget from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🧊️model-catalog-budget/🔣️.json" with { type: "json" };
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { planOf, unitsOfAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts";
import { unitFindings } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔬️unit/🟦️.ts";

const [id, target, out, mode] = process.argv.slice(2) as [string, string, string, string | undefined];
let catalog: string | undefined;
if (mode === "broken") {
  const temporary = mkdtempSync(join(tmpdir(), "staffage-broken-catalog-"));
  const real = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
  const manifest = JSON.parse(readFileSync(join(DEFAULT_CATALOG_ROOT, "🔣️.json"), "utf8"));
  manifest.categories = manifest.categories.filter((c: { folder: string }) => c.folder === real.categoryFolder);
  writeFileSync(join(temporary, "🔣️.json"), JSON.stringify(manifest));
  cpSync(join(DEFAULT_CATALOG_ROOT, "🌤️environments"), join(temporary, "🌤️environments"), { recursive: true });
  mkdirSync(join(temporary, real.categoryFolder, id), { recursive: true });
  const document = JSON.parse(readFileSync(real.path, "utf8"));
  document.asset.dimensions.heightM *= 1.4;
  writeFileSync(join(temporary, real.categoryFolder, id, "🔣️.json"), JSON.stringify(document));
  catalog = temporary;
}
const entry = (await assetPathsFromFiles(catalog)).find((e) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
const plan = planOf(asset);
const run = async (limit: number) => {
  const units = unitsOfAsset(id, plan, { ...budget, targetSeconds: limit });
  const findings: string[] = [];
  const timings: { unit: string; seconds: number; findings: number }[] = [];
  for (const unit of units) {
    const started = performance.now();
    const own = await unitFindings(unit, asset, catalog);
    findings.push(...own);
    timings.push({ unit: unit.id, seconds: Math.round((performance.now() - started) / 100) / 10, findings: own.length });
    (globalThis as { Bun?: { gc(force: boolean): void } }).Bun?.gc(true);
  }
  return { units: units.map((u) => ({ id: u.id, clips: u.group?.clips.length ?? plan.clips.length, poses: u.group?.poses.length ?? plan.poses.length })), timings, findings: [...new Set(findings)].sort() };
};
const whole = target === "whole" ? await run(1e9) : undefined;
const split = target === "whole" ? undefined : await run(Number(target));
writeFileSync(out, JSON.stringify({ id, mode: mode ?? "real", whole, split }, null, 1));
console.log(JSON.stringify({ id, mode: mode ?? "real", wholeFindings: whole?.findings.length, splitFindings: split?.findings.length, units: split?.units.length ?? 1 }));
if (catalog !== undefined) rmSync(catalog, { recursive: true, force: true });
