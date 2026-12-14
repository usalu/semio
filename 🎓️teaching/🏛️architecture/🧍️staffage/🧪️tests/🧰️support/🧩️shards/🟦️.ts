/** 🧩️ The sharding of a catalog-wide sweep over case folders: either by count (the shard count is derived from the item count and a budget fixture: long budget of a case, share of it to fill, measured seconds per item; items are dealt round-robin) or by work (units with estimated seconds are packed into as few shards as keep each under a target, see {@link packUnits}); a quick scenario proves that every item is covered exactly once.
 *
 * @see ../../🧊️model-catalog/🟦️.ts — the model sweep
 * @see ../../🧊️three-views/🟦️.ts — the three-views sweep
 */
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import type { Check } from "../✅️judge/🟦️.ts";

/** 💰️ The budget a shard fits: `budgetSeconds` of one case, of which the share `fill` is planned with `secondsPerItem` measured seconds per item. */
export type ShardBudget = { readonly budgetSeconds: number; readonly fill: number; readonly secondsPerAsset: number };

/** ⏱️ The items one shard may hold. */
export const shardCapacity = (budget: ShardBudget): number => Math.max(1, Math.floor((budget.budgetSeconds * budget.fill) / budget.secondsPerAsset));

/** 🔢️ The number of shards for `items` items: as few as hold every item within {@link shardCapacity}. */
export const shardCountOf = (budget: ShardBudget, items: number): number => Math.max(1, Math.ceil(items / shardCapacity(budget)));

/** 🃏️ The items of shard `index` (from 0) of `count`: dealt round-robin, so the shards together hold every item once and differ by at most one. */
export const dealt = <T>(items: readonly T[], index: number, count: number): T[] => items.filter((_, position) => position % count === index);

/** 🧪️ The checks of the quick scenario that proves the sharding: the derived count, one case folder per shard dealing its own shard and none beyond, every item dealt exactly once at counts around the derived one, no shard above the budget. `tests` is the folder of the cases, `prefix` the name of a shard folder before its number. */
export function shardCoverageChecks(options: { readonly budget: ShardBudget; readonly items: readonly string[]; readonly tests: string; readonly prefix: string }): Check[] {
  const { budget, items, tests, prefix } = options;
  const shards = shardCountOf(budget, items.length);
  const folder = new RegExp(`^${prefix}(\\d+)$`, "u");
  return [
    ["derives the shard count from the item count, the budget of a case and the measured seconds per item", () => {
      expect(budget.secondsPerAsset).toBeGreaterThan(0);
      expect(budget.fill).toBeGreaterThan(0);
      expect(budget.fill).toBeLessThanOrEqual(1);
      expect(shards).toBe(Math.ceil(items.length / shardCapacity(budget)));
      expect(Math.ceil(items.length / shards) * budget.secondsPerAsset).toBeLessThanOrEqual(budget.budgetSeconds * budget.fill);
    }],
    ["has one case folder per shard, numbered from 1, each dealing its own shard, and none beyond", () => {
      const found = readdirSync(tests).flatMap((name) => (folder.exec(name) === null ? [] : [Number(folder.exec(name)![1])])).sort((a, b) => a - b);
      expect(found).toEqual(Array.from({ length: shards }, (_, i) => i + 1));
      for (const n of found) expect(readFileSync(join(tests, `${prefix}${n}`, "🟦️.ts"), "utf8")).toContain(`shardScenarios(${n - 1})`);
    }],
    ["deals every item to exactly one shard, at the derived count and at every count around it", () => {
      for (const count of [...new Set([1, 2, shards - 1, shards, shards + 1, shards + 5, items.length])].filter((c) => c >= 1)) {
        const parts = Array.from({ length: count }, (_, index) => dealt(items, index, count));
        expect(parts.flat().sort(), `${count} shards`).toEqual([...items].sort());
        expect(Math.max(...parts.map((p) => p.length)) - Math.min(...parts.map((p) => p.length)), `${count} shards differ by at most one`).toBeLessThanOrEqual(1);
      }
    }],
    ["holds no more items in a shard than the budget of a case allows", () => {
      for (let index = 0; index < shards; index++) expect(dealt(items, index, shards).length, `shard ${index + 1}`).toBeLessThanOrEqual(shardCapacity(budget));
    }],
  ];
}


/** 📦️ One unit of work of a sweep: a unique `id` and the estimated `seconds` it takes. */
export type Unit = { readonly id: string; readonly seconds: number };

/** 🎯️ What the packing of units into shards needs: shards fill up to `targetSeconds`, a margin below the long budget of a case so that load does not break it. */
export type PackBudget = { readonly targetSeconds: number };

const loadOf = (units: readonly Unit[]): number => units.reduce((sum, unit) => sum + unit.seconds, 0);

/** 🧮️ Packs `units` into the fewest shards whose load stays at most `targetSeconds`; a unit above the target stands alone in a shard of its own. Longest unit first into the least loaded shard, ties by lowest index, so the result is a pure function of the units and the target. Within a shard the units keep their order in `units`; the shards of single large units come last. */
export function packUnits(units: readonly Unit[], budget: PackBudget): string[][] {
  const large = units.filter((unit) => unit.seconds > budget.targetSeconds);
  const small = units.filter((unit) => unit.seconds <= budget.targetSeconds);
  const order = [...small].sort((a, b) => b.seconds - a.seconds || (a.id < b.id ? -1 : 1));
  const packed: string[][] = [];
  if (small.length > 0) {
    for (let count = Math.max(1, Math.ceil(loadOf(small) / budget.targetSeconds)); ; count++) {
      const shards = Array.from({ length: count }, () => ({ load: 0, ids: new Set<string>() }));
      for (const unit of order) {
        const least = shards.reduce((best, shard) => (shard.load < best.load ? shard : best));
        least.load += unit.seconds;
        least.ids.add(unit.id);
      }
      if (shards.every((shard) => shard.load <= budget.targetSeconds + 1e-9) || count >= small.length) {
        packed.push(...shards.map((shard) => small.filter((unit) => shard.ids.has(unit.id)).map((unit) => unit.id)).filter((ids) => ids.length > 0));
        break;
      }
    }
  }
  return [...packed, ...large.sort((a, b) => b.seconds - a.seconds || (a.id < b.id ? -1 : 1)).map((unit) => [unit.id])];
}

/** 🪜️ Packs the `stages` one after the other: the shards of a stage come after the shards of the stages before it, so the units that must run last form the last stages. */
export const packUnitsStaged = (stages: readonly (readonly Unit[])[], budget: PackBudget): string[][] => stages.flatMap((units) => packUnits(units, budget));

/** 🧪️ The checks of the quick scenario that proves a packing by work: one case folder per shard (numbered from 1, each dealing its own shard, none beyond), every unit in exactly one shard, no shard above the target unless it holds one unit alone. */
export function packCoverageChecks(options: { readonly units: readonly Unit[]; readonly shards: readonly (readonly string[])[]; readonly budget: PackBudget; readonly tests: string; readonly prefix: string }): Check[] {
  const { units, shards, budget, tests, prefix } = options;
  const folder = new RegExp(`^${prefix}(\\d+)$`, "u");
  const seconds = new Map(units.map((unit) => [unit.id, unit.seconds]));
  return [
    ["has one case folder per shard, numbered from 1, each dealing its own shard, and none beyond", () => {
      const found = readdirSync(tests).flatMap((name) => (folder.exec(name) === null ? [] : [Number(folder.exec(name)![1])])).sort((a, b) => a - b);
      expect(found).toEqual(Array.from({ length: shards.length }, (_, i) => i + 1));
      for (const n of found) expect(readFileSync(join(tests, `${prefix}${n}`, "🟦️.ts"), "utf8")).toContain(`shardScenarios(${n - 1})`);
    }],
    ["puts every unit in exactly one shard", () => {
      expect(new Set(units.map((unit) => unit.id)).size, "unit ids are unique").toBe(units.length);
      expect(shards.flat().sort()).toEqual(units.map((unit) => unit.id).sort());
    }],
    ["keeps every shard within the target, or alone with its one unit above it", () => {
      const largest = Math.max(0, ...units.map((unit) => unit.seconds));
      shards.forEach((ids, index) => {
        const load = ids.reduce((sum, id) => sum + seconds.get(id)!, 0);
        expect(load <= Math.max(budget.targetSeconds, largest) + 1e-9 && (load <= budget.targetSeconds + 1e-9 || ids.length === 1), `shard ${index + 1} holds ${load.toFixed(0)} s`).toBe(true);
      });
    }],
  ];
}
