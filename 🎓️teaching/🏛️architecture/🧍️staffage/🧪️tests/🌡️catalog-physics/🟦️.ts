/** 🌡️ Catalog physics: every named pose and the first clip of every catalog asset solves to finite fields under its reference environment; every body sits at its species' core temperature
 * in its default pose; surfaces stay between physical bounds; inactive and passive things stay near the air. */
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { sum } from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { STAFFAGE_ROOT } from "../🧰️support/🧰️.ts";
import { catalogAsset, catalogIds } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveThermal, solveThermalAt } from "../../🔨️modules/🌡️thermal/🟦️.ts";

const CORE: Readonly<Record<string, readonly [number, number]>> = { human: [36.0, 38.0], dog: [37.5, 39.5], cat: [37.5, 39.5], horse: [37.0, 39.2], cow: [37.8, 39.5], deer: [37.5, 40.0], bird: [40.5, 42.5], sheep: [38.5, 40.0], goat: [38.5, 40.0], pig: [38.0, 40.0], fox: [38.0, 40.0], squirrel: [37.5, 39.5], hedgehog: [34.0, 37.5], duck: [40.5, 42.5], gull: [40.5, 42.5] };
/** 🧾️ Content defects reported in the ticket file thermal-v2.md (asset data, not solver): exempt from the surface lower bound until the content worker fixes them. */
const KNOWN_COLD_SURFACE_DEFECTS: ReadonlySet<string> = new Set();
const finite = (value: unknown): boolean => !JSON.stringify(value, (_, v) => (typeof v === "number" && !Number.isFinite(v) ? "NaN" : v)).includes('"NaN"');

const CATALOG = join(STAFFAGE_ROOT, "🗂️catalog");
const jsonIds = (): string[] =>
  readdirSync(CATALOG, { withFileTypes: true })
    .filter((folder) => folder.isDirectory() && folder.name !== "🎭️styles")
    .flatMap((folder) => readdirSync(join(CATALOG, folder.name), { withFileTypes: true }).filter((entry) => entry.isDirectory() && existsSync(join(CATALOG, folder.name, entry.name, "🔣️.json"))).map((entry) => entry.name))
    .sort();
const jsonAsset = (id: string): any => {
  for (const folder of readdirSync(CATALOG)) {
    const file = join(CATALOG, folder, id, "🔣️.json");
    if (existsSync(file)) return JSON.parse(readFileSync(file, "utf8")).asset;
  }
  throw new Error(`no asset ${id}`);
};
const withBody = (): string[] => catalogIds().filter((id) => catalogAsset(id).thermal.body);

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "catalog-size": {
      subject: () => {
        const ids = catalogIds();
        assert.ok(ids.length >= 48);
        return { projection: { enough: true, ids: [...ids].sort() } };
      },
      oracle: () => ({ projection: { enough: jsonIds().length >= 48, ids: jsonIds() } }),
    },
    "poses-and-clips": {
      subject: () => ({
        projection: catalogIds().map((id) => {
          const asset = catalogAsset(id);
          const poses = asset.poses.filter((p) => !p.key);
          for (const pose of poses) assert.ok(finite(solveThermal(evaluate(asset, { kind: "pose", pose: pose.id }))), `${id} ${pose.id}`);
          const clip = asset.clips[0];
          if (clip) {
            const field = solveThermalAt(asset, { kind: "clip", clip: clip.id, timeS: clip.durationS * 0.37 });
            assert.ok(finite(field), `${id} clip`);
            if (!KNOWN_COLD_SURFACE_DEFECTS.has(id)) for (const r of Object.values(field.regions)) assert.ok(r.surfaceTempC > -60, `${id} ${r.surfaceTempC}`);
          }
          return { id, poses: poses.length, clipInstant: clip !== undefined };
        }),
      }),
      oracle: () => ({
        projection: jsonIds().map((id) => {
          const asset = jsonAsset(id);
          return { id, poses: sum([0, ...asset.poses.map((pose: { key?: boolean }) => (pose.key ? 0 : 1))]), clipInstant: (asset.clips ?? []).length > 0 };
        }),
      }),
    },
    "core-temperature": {
      subject: () => ({
        projection: withBody().map((id) => {
          const asset = catalogAsset(id);
          const body = asset.thermal.body!;
          const field = solveThermal(evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }));
          const [lo, hi] = CORE[body.species]!;
          assert.ok(field.body!.coreTempC > lo, id);
          assert.ok(field.body!.coreTempC < hi, id);
          assert.ok(field.body!.meanSkinTempC < field.body!.coreTempC, id);
          for (const r of Object.values(field.regions)) if (r.skinTempC !== null) assert.ok(r.skinTempC <= field.body!.coreTempC + 1e-9, id);
          return { id, species: body.species, speciesKnown: true };
        }),
      }),
      oracle: () => ({
        projection: jsonIds().filter((id) => jsonAsset(id).thermal.body).map((id) => {
          const species = jsonAsset(id).thermal.body.species;
          return { id, species, speciesKnown: species in CORE };
        }),
      }),
    },
    "passive-bounds": {
      subject: () => ({
        projection: catalogIds().map((id) => {
          const asset = catalogAsset(id);
          const field = solveThermal(evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }));
          const env = field.environment;
          let passive = 0;
          for (const region of asset.thermal.regions) {
            if (region.model !== "passive") continue;
            passive += 1;
            const r = field.regions[region.id]!;
            assert.ok(r.surfaceTempC > Math.min(env.airTempC, env.skyTempC ?? env.airTempC) - 25, `${id} ${region.id}`);
            assert.ok(r.surfaceTempC < env.airTempC + 45, `${id} ${region.id}`);
          }
          return { id, passiveRegions: passive };
        }),
      }),
      oracle: () => ({ projection: jsonIds().map((id) => ({ id, passiveRegions: sum([0, ...jsonAsset(id).thermal.regions.map((region: { model: string }) => (region.model === "passive" ? 1 : 0))]) })) }),
    },
  },
});
