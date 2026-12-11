/** ⚡️ Total power of an asset: hand-derived vectors, a cross-check of every sum with d3-array's exact `fsum` and of the metabolic heat with mathjs (the oracle), the catalog invariants and the manifest agreement.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://d3js.org/d3-array/summarize#fsum
 */
import assert from "node:assert/strict";
import { descending, every, fsum, sort, some } from "d3-array";
import { evaluate as evaluateExpression } from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/⚡️asset-power/🔣️.json" with { type: "json" };
import manifestDocument from "../../🗂️catalog/🔣️.json" with { type: "json" };
import type { Asset, Manifest } from "../../🧬️schema/🟦️.ts";
import { catalogAsset, catalogIds } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { POWER_TOLERANCE_W, powerOf, totalPowerW, validateAsset, validateManifest } from "../../📦️packages/🟦️typescript/🟦️.ts";

const manifest = manifestDocument as unknown as Manifest;
const assets = catalogIds().map((id) => catalogAsset(id, false));
const twoDecimals = (value: number): number => Math.round(value * 100) / 100;
const ids = fixture.cases.map((c) => c.asset);
const bodies = () => assets.filter((asset) => asset.thermal.body !== undefined);
const carriers = () => assets.filter((asset) => asset.thermal.passengers.length > 0);
const metabolicInputs = (asset: Asset) => {
  const body = asset.thermal.body!;
  const pose = asset.poses.find((candidate) => candidate.id === asset.presentation.defaultPose)!;
  return { basal: body.basalMetabolismW, met: pose.thermal.activityMet ?? asset.thermal.baseMet ?? 1, metW: body.metWM2, area: body.skinAreaM2 };
};
const metabolicPlain = (asset: Asset): number => {
  const v = metabolicInputs(asset);
  return Math.max(v.basal, v.met * v.metW * v.area);
};
const metabolicMathjs = (asset: Asset): number => evaluateExpression("max(basal, met * metW * area)", metabolicInputs(asset)) as number;
const bodyElement = (asset: Asset) => powerOf(asset).elements.find((candidate) => candidate.kind === "body")!;
const heated = (asset: Asset): boolean => asset.thermal.regions.some((region) => (region.operating !== undefined && region.operating.heatW !== 0) || region.hydronic !== undefined);
const rated = (asset: Asset): boolean => asset.thermal.regions.some((region) => region.ratedPowerW !== undefined);
const stale = (): Manifest => ({ ...manifest, entries: manifest.entries.map((entry) => (entry.id === "electric-kettle" ? { ...entry, powerW: 1900 } : entry)) });
const kettle = () => catalogAsset("electric-kettle");
const patched = (regionId: string, change: object): Asset => ({ ...kettle(), thermal: { ...kettle().thermal, regions: kettle().thermal.regions.map((region) => (region.id === regionId ? { ...region, ...change } : region)) } });
const paths = (asset: Asset): string[] => validateAsset(asset).filter((issue) => issue.code === "power-rated-invalid").map((issue) => issue.path);
const RATING_CASES: readonly (readonly [string, object, string[]])[] = [
  ["handle", { ratedPowerW: 10 }, ["thermal.regions.handle.ratedPowerW"]],
  ["handle", { ratedPowerBasis: "passive" }, ["thermal.regions.handle.ratedPowerW"]],
  ["handle", { ratedPowerW: 5, ratedPowerBasis: "passive" }, ["thermal.regions.handle.ratedPowerW"]],
  ["water", { ratedPowerW: -1, ratedPowerBasis: "electrical-input" }, ["thermal.regions.water.ratedPowerW"]],
  ["handle", { ratedPowerW: 10, ratedPowerBasis: "electrical-input" }, []],
  ["handle", { ratedPowerW: 0, ratedPowerBasis: "passive" }, []],
];
const expectedPaths = (regionId: string, change: Record<string, unknown>): string[] => {
  const region = { ...kettle().thermal.regions.find((candidate) => candidate.id === regionId)!, ...change } as { ratedPowerW?: number; ratedPowerBasis?: string };
  const hasRating = region.ratedPowerW !== undefined;
  const hasBasis = region.ratedPowerBasis !== undefined;
  const invalid = hasRating !== hasBasis || (hasRating && region.ratedPowerW! < 0) || (region.ratedPowerBasis === "passive" && (region.ratedPowerW ?? 0) > 0);
  return invalid ? [`thermal.regions.${regionId}.ratedPowerW`] : [];
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "hand-derived-vectors": {
      subject: () => ({
        projection: fixture.cases.map((c) => {
          const power = powerOf(catalogAsset(c.asset));
          assert.ok(Math.abs(power.totalW - c.totalW) <= fixture.toleranceW);
          return { asset: c.asset, totalWithinTolerance: true, parts: power.elements.map((element) => [element.id, twoDecimals(element.powerW)]) };
        }),
      }),
      oracle: () => ({ projection: fixture.cases.map((c) => ({ asset: c.asset, totalWithinTolerance: Math.abs(fsum(c.parts, ([, watts]) => watts as number) - c.totalW) <= fixture.toleranceW, parts: c.parts.map(([part, watts]) => [part, watts]) })) }),
    },
    "exact-sum": {
      subject: () => ({
        projection: ids.map((id) => {
          const power = powerOf(catalogAsset(id));
          assert.ok(Math.abs(power.totalW - power.elements.reduce((sum, element) => sum + element.powerW, 0)) < 1e-9);
          assert.equal(totalPowerW(catalogAsset(id)), power.totalW);
          return { asset: id, totalIsSum: true, helperAgrees: true };
        }),
      }),
      oracle: () => ({ projection: ids.map((id) => ({ asset: id, totalIsSum: Math.abs(powerOf(catalogAsset(id)).totalW - fsum(powerOf(catalogAsset(id)).elements, (element) => element.powerW)) < 1e-9, helperAgrees: totalPowerW(catalogAsset(id)) === powerOf(catalogAsset(id)).totalW })) }),
    },
    "metabolic-heat": {
      subject: () => {
        assert.ok(bodies().length >= 40);
        for (const asset of bodies()) assert.ok(Math.abs(bodyElement(asset).powerW - metabolicPlain(asset)) < 1e-9, asset.id);
        return { projection: { atLeastFortyBodies: true, allAgree: true } };
      },
      oracle: () => ({ projection: { atLeastFortyBodies: bodies().length >= 40, allAgree: every(bodies(), (asset) => Math.abs(bodyElement(asset).powerW - metabolicMathjs(asset)) < 1e-9) } }),
    },
    passengers: {
      subject: () => {
        assert.ok(carriers().length >= 2);
        for (const asset of carriers()) assert.equal(powerOf(asset).elements.filter((element) => element.kind === "passenger").length, asset.thermal.passengers.length);
        return { projection: { atLeastTwoCarriers: true, onePassengerElementEach: true } };
      },
      oracle: () => ({ projection: { atLeastTwoCarriers: carriers().length >= 2, onePassengerElementEach: every(carriers(), (asset) => fsum(powerOf(asset).elements, (element) => (element.kind === "passenger" ? 1 : 0)) === asset.thermal.passengers.length) } }),
    },
    "finite-non-negative": {
      subject: () => {
        for (const asset of assets) {
          const power = powerOf(asset);
          assert.ok(Number.isFinite(power.totalW), asset.id);
          assert.ok(power.totalW >= 0, asset.id);
          assert.equal(power.totalW > 0, asset.thermal.body !== undefined || asset.thermal.passengers.length > 0 || asset.thermal.regions.some((region) => (region.ratedPowerW ?? 0) > 0), asset.id);
        }
        return { projection: { finite: true, nonNegative: true, positiveExactlyWithSource: true } };
      },
      oracle: () => ({
        projection: {
          finite: every(assets, (asset) => Number.isFinite(powerOf(asset).totalW)),
          nonNegative: every(assets, (asset) => powerOf(asset).totalW >= 0),
          positiveExactlyWithSource: every(assets, (asset) => powerOf(asset).totalW > 0 === (asset.thermal.body !== undefined || asset.thermal.passengers.length > 0 || some(asset.thermal.regions, (region) => (region.ratedPowerW ?? 0) > 0))),
        },
      }),
    },
    nameplate: {
      subject: () => {
        for (const asset of assets) if (heated(asset)) assert.ok(rated(asset), `${asset.id} has operating heat but no ratedPowerW`);
        return { projection: { everyHeatedAssetRated: true } };
      },
      oracle: () => ({ projection: { everyHeatedAssetRated: every(assets, (asset) => !heated(asset) || rated(asset)) } }),
    },
    "rating-basis": {
      subject: () => {
        for (const asset of assets)
          for (const region of asset.thermal.regions) {
            if (region.ratedPowerW === undefined) continue;
            assert.notEqual(region.ratedPowerBasis, undefined, `${asset.id}/${region.id}`);
            assert.equal(region.ratedPowerBasis === "passive", region.ratedPowerW === 0, `${asset.id}/${region.id}`);
          }
        return { projection: { everyRatingHasBasis: true, passiveExactlyAtZero: true } };
      },
      oracle: () => {
        const regions = assets.flatMap((asset) => asset.thermal.regions).filter((region) => region.ratedPowerW !== undefined);
        return { projection: { everyRatingHasBasis: every(regions, (region) => region.ratedPowerBasis !== undefined), passiveExactlyAtZero: every(regions, (region) => (region.ratedPowerBasis === "passive") === (region.ratedPowerW === 0)) } };
      },
    },
    "engine-rating": {
      subject: () => {
        assert.ok(totalPowerW(catalogAsset("wheel-loader")) > 100000);
        assert.ok(totalPowerW(catalogAsset("city-car")) > 50000);
        assert.ok(totalPowerW(catalogAsset("heat-pump-outdoor-unit")) < 5000);
        return { projection: { loaderAbove100kW: true, carAbove50kW: true, heatPumpBelow5kW: true } };
      },
      oracle: () => ({
        projection: {
          loaderAbove100kW: evaluateExpression("watts > 100000", { watts: fsum(powerOf(catalogAsset("wheel-loader")).elements, (element) => element.powerW) }) === true,
          carAbove50kW: evaluateExpression("watts > 50000", { watts: fsum(powerOf(catalogAsset("city-car")).elements, (element) => element.powerW) }) === true,
          heatPumpBelow5kW: evaluateExpression("watts < 5000", { watts: fsum(powerOf(catalogAsset("heat-pump-outdoor-unit")).elements, (element) => element.powerW) }) === true,
        },
      }),
    },
    "largest-first": {
      subject: () => {
        for (const asset of assets) {
          const watts = powerOf(asset).elements.map((element) => element.powerW);
          assert.deepEqual(watts, [...watts].sort((a, b) => b - a), asset.id);
        }
        return { projection: { everyAssetSortedDescending: true } };
      },
      oracle: () => ({ projection: { everyAssetSortedDescending: every(assets, (asset) => { const watts = powerOf(asset).elements.map((element) => element.powerW); return JSON.stringify(watts) === JSON.stringify(sort(watts, descending)); }) } }),
    },
    "manifest-in-step": {
      subject: () => {
        for (const entry of manifest.entries) assert.ok(Math.abs(entry.powerW - totalPowerW(assets.find((candidate) => candidate.id === entry.id)!)) <= POWER_TOLERANCE_W, entry.id);
        assert.deepEqual(validateManifest(manifest, assets).filter((issue) => issue.code === "manifest-power-mismatch"), []);
        return { projection: { entriesWithinTolerance: manifest.entries.length, mismatchIssues: 0 } };
      },
      oracle: () => ({ projection: { entriesWithinTolerance: manifest.entries.filter((entry) => Math.abs(entry.powerW - fsum(powerOf(assets.find((candidate) => candidate.id === entry.id)!).elements, (element) => element.powerW)) <= POWER_TOLERANCE_W).length, mismatchIssues: manifest.entries.filter((entry) => Math.abs(entry.powerW - fsum(powerOf(assets.find((candidate) => candidate.id === entry.id)!).elements, (element) => element.powerW)) > POWER_TOLERANCE_W).length } }),
    },
    "stale-manifest": {
      subject: () => {
        const issues = validateManifest(stale(), assets).filter((issue) => issue.code === "manifest-power-mismatch");
        assert.equal(issues.length, 1);
        return { projection: { mismatchIssues: issues.length } };
      },
      oracle: () => ({ projection: { mismatchIssues: stale().entries.filter((entry) => Math.abs(entry.powerW - fsum(powerOf(assets.find((candidate) => candidate.id === entry.id)!).elements, (element) => element.powerW)) > POWER_TOLERANCE_W).length } }),
    },
    "rating-validation": {
      subject: () => ({
        projection: RATING_CASES.map(([regionId, change, want]) => {
          assert.deepEqual(paths(patched(regionId, change)), want);
          return { region: regionId, change, paths: paths(patched(regionId, change)) };
        }),
      }),
      oracle: () => ({ projection: RATING_CASES.map(([regionId, change]) => ({ region: regionId, change, paths: expectedPaths(regionId, change as Record<string, unknown>) })) }),
    },
  },
});
