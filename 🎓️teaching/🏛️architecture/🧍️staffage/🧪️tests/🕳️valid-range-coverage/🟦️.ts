/** 🕳️ Subject of the drawing-coverage contract (`valid-range-gap`): the owned scan and the owned validator find the holes of the valid ranges in the promised preset bands, and shapely (🐍️.py) is the oracle that must find the same holes on the denominator axis.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🕳️valid-range-coverage/🔣️.json — the vectors
 * @see ../../🔨️modules/🗂️catalog/🟦️.ts — `uncoveredDenominators`
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { SCALE_BANDS, SCALE_DENOMINATORS } from "../../🧬️schema/🟦️.ts";
import type { Asset, Representation } from "../../🧬️schema/🟦️.ts";
import { uncoveredDenominators, validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";

type Range = readonly [number, number] | "unavailable";
type Vectors = { bands: Record<string, [number, number]>; cases: { name: string; ranges: Record<string, Range>; gaps: [number, number, number][] }[] };

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path: string) => JSON.parse(readFileSync(join(root, path), "utf8"));
const vectors = read("🧫️fixtures/🕳️valid-range-coverage/🔣️.json") as Vectors;
const sample: Asset = read("🧫️fixtures/👤️sample-figure/🔣️.json").asset;
const fail = (message: string): never => { throw new Error(message); };

function withRanges(ranges: Record<string, Range>): Asset {
  const asset = structuredClone(sample) as { -readonly [K in keyof Asset]: Asset[K] };
  const representations: Record<string, Representation> = { ...asset.representations };
  for (const [key, range] of Object.entries(ranges)) {
    const authored = representations[key]!;
    representations[key] =
      range === "unavailable"
        ? ({ status: "unavailable", denominator: authored.denominator, cause: "below-printable-feature", reason: { en: "Vector case.", de: "Vektorfall." }, limitingFeature: { en: "Vector case.", de: "Vektorfall." }, limitingSizeM: 0.01, alternatives: [{ kind: "scale", denominator: 50 }] } as unknown as Representation)
        : ({ ...authored, validRange: { minDenominator: range[0], maxDenominator: range[1] } } as Representation);
  }
  asset.representations = representations as Asset["representations"];
  return asset as Asset;
}

const bandsOf = () => SCALE_BANDS as Record<string, readonly [number, number]>;
const sameJson = (left: unknown, right: unknown): boolean => JSON.stringify(left) === JSON.stringify(right);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "promised-bands": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const gaps = uncoveredDenominators(withRanges(c.ranges));
          if (!sameJson(gaps.map((gap) => [gap.from, gap.to, gap.border]), c.gaps)) fail(`${c.name}: the holes are not the listed ones`);
          return gaps.map((gap) => [gap.from, gap.to]);
        }),
      }),
    },
    "validator-findings": {
      subject: () => ({
        projection: vectors.cases.map((c) => {
          const issues = validateAsset(withRanges(c.ranges)).filter((issue) => issue.code === "valid-range-gap");
          if (!sameJson(issues.map((issue) => [issue.path, issue.data?.from, issue.data?.to]), c.gaps.map(([from, to, border]) => [`representations.${border}.validRange`, from, to]))) fail(`${c.name}: the findings are not one per hole`);
          for (const issue of issues) if (issue.message.en.length * issue.message.de.length <= 0) fail(`${c.name}: a finding has no message in both languages`);
          return issues.map((issue) => [issue.data?.from, issue.data?.to]);
        }),
      }),
    },
    "independent-oracle": { subject: () => ({ projection: vectors.cases.map((c) => c.gaps.map(([from, to]) => [from, to])) }) },
    "schema-bands": {
      subject: () => {
        const schema = read("🧬️schema/🔣️.json");
        if (!sameJson(schema.$defs.ScaleBands.const, SCALE_BANDS)) fail("the ScaleBands of the schema differ from the implementation");
        if (!sameJson(vectors.bands, SCALE_BANDS)) fail("the bands of the vectors differ from the implementation");
        const ordered = [...SCALE_DENOMINATORS].sort((p, q) => p - q).map((denominator) => bandsOf()[`${denominator}`]!);
        if (ordered[0]![0] !== 20 || ordered[ordered.length - 1]![1] !== 1000) fail("the bands do not span 1:20…1:1000");
        ordered.forEach((band, i) => {
          if (!(band[0] < band[1])) fail("a band is empty");
          if (i > 0 && band[0] !== ordered[i - 1]![1]) fail("the bands do not meet");
        });
        for (const denominator of SCALE_DENOMINATORS) if (!(bandsOf()[`${denominator}`]![0] <= denominator && denominator <= bandsOf()[`${denominator}`]![1])) fail(`${denominator} lies outside its band`);
        return { projection: { bands: SCALE_BANDS, tiles: true } };
      },
    },
    "catalog-holes": {
      subject: () => {
        const catalog = join(root, "🗂️catalog");
        const holes: string[] = [];
        for (const category of readdirSync(catalog).filter((name) => name !== "🎭️styles" && statSync(join(catalog, name)).isDirectory()))
          for (const slug of readdirSync(join(catalog, category)).filter((name) => statSync(join(catalog, category, name)).isDirectory())) {
            let asset: Asset;
            try {
              asset = (JSON.parse(readFileSync(join(catalog, category, slug, "🔣️.json"), "utf8")) as { asset: Asset }).asset;
            } catch {
              continue;
            }
            if (asset?.representations === undefined) continue;
            for (const gap of uncoveredDenominators(asset)) holes.push(`${asset.category}/${asset.id} 1:${gap.from}…1:${gap.to}`);
          }
        return { projection: holes };
      },
    },
  },
});
