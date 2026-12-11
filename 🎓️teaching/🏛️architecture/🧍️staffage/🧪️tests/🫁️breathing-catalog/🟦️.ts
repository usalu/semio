/** 🫁️ Subject of the breathing catalog rules: the owned fixture loader reads the catalog and the rules of respiration, breath emitters, transpiration and operating keys are checked on it; numpy (🐍️.py) reads the files again and must answer alike.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://numpy.org/doc/stable/reference/generated/numpy.isclose.html
 */
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { catalogAsset, catalogIds } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";

const assets = catalogIds().map((id) => catalogAsset(id, false));
const humans = assets.filter((a) => a.thermal.body?.species === "human");
const adults = humans.filter((a) => a.thermal.body!.massKg >= 40);
const trees = assets.filter((a) => a.thermal.regions.some((r) => r.model === "leaf"));
const RESTING_MET = 1.2;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "human-census": {
      subject: () => {
        expect(humans.length).toBeGreaterThanOrEqual(25);
        expect(adults.length).toBeGreaterThanOrEqual(24);
        return { projection: { humans: humans.map((a) => a.id), adults: adults.map((a) => a.id) } };
      },
    },
    "resting-rate": {
      subject: () => {
        const projection: Record<string, unknown> = {};
        for (const asset of adults) {
          const patterns = asset.thermal.respiration!.patterns;
          const rows: unknown[] = [];
          for (const pose of asset.poses) {
            const met = pose.thermal.activityMet;
            if (met === undefined || met > RESTING_MET) continue;
            const pattern = patterns.find((p) => p.id === (pose.thermal.breathing ?? patterns[0]!.id))!;
            expect(pattern.rateBpm, `${pose.id} (${met} met) uses ${pattern.id}`).toBeGreaterThanOrEqual(12);
            expect(pattern.rateBpm, `${pose.id} (${met} met) uses ${pattern.id}`).toBeLessThanOrEqual(16);
            rows.push([pose.id, pattern.id, pattern.rateBpm]);
          }
          projection[asset.id] = rows;
        }
        return { projection };
      },
    },
    "pattern-cycle": {
      subject: () => {
        const projection: Record<string, unknown> = {};
        for (const asset of humans) {
          for (const p of asset.thermal.respiration!.patterns) {
            expect(p.exhaleFraction, p.id).toBeGreaterThanOrEqual(p.inhaleFraction);
            expect(p.inhaleFraction + p.pauseAfterInhaleFraction + p.exhaleFraction + p.pauseAfterExhaleFraction, p.id).toBeCloseTo(1, 9);
          }
          projection[asset.id] = asset.thermal.respiration!.patterns.map((p) => [p.id, true, true]);
        }
        return { projection };
      },
    },
    "breath-emitters": {
      subject: () => {
        const projection: Record<string, unknown> = {};
        for (const asset of humans) {
          const bodies = [{ respiration: asset.thermal.respiration!, head: true }, ...asset.thermal.passengers.flatMap((p) => (p.respiration === undefined ? [] : [{ respiration: p.respiration, head: false }]))];
          const rows: unknown[] = [];
          for (const { respiration, head } of bodies)
            for (const emitterId of [respiration.noseEmitter, respiration.mouthEmitter]) {
              const emitter = asset.thermal.emitters.find((e) => e.id === emitterId);
              expect(emitter?.kind, `${emitterId}`).toBe("breath");
              const anchor = asset.anchors.find((a) => a.id === emitter!.anchor);
              expect(anchor, `anchor ${emitter!.anchor}`).toBeDefined();
              expect(asset.rig.bones.some((b) => b.id === anchor!.bone), `bone ${anchor!.bone}`).toBe(true);
              if (head) expect(anchor!.bone).toMatch(/head/);
              rows.push([head, emitterId, anchor!.id, anchor!.bone]);
            }
          projection[asset.id] = rows;
        }
        return { projection };
      },
    },
    "tree-transpiration": {
      subject: () => {
        const projection: Record<string, unknown> = {};
        for (const asset of trees) {
          const leaves = new Set(asset.thermal.regions.filter((r) => r.model === "leaf").map((r) => r.id));
          const transpiration = asset.thermal.emitters.filter((e) => e.kind === "transpiration");
          expect(transpiration.length).toBeGreaterThan(0);
          for (const e of transpiration) expect(leaves.has(e.region!), e.id).toBe(true);
          const plumes = asset.thermal.emitters.filter((x) => x.kind === "plume");
          for (const e of plumes) expect(leaves.has(e.region ?? ""), `${e.id} plume over a leaf region`).toBe(false);
          projection[asset.id] = { leaves: [...leaves].sort(), transpiration: transpiration.map((e) => e.id), plumes: plumes.map((e) => e.id) };
        }
        return { projection };
      },
    },
    "operating-keys": {
      subject: () => {
        let emitters = 0, keyed = 0, regioned = 0, mandatory = 0;
        for (const asset of assets) {
          const keys = new Set(asset.thermal.operating.map((o) => o.id));
          const regions = new Set(asset.thermal.regions.map((r) => r.id));
          for (const e of asset.thermal.emitters) {
            emitters++;
            if (e.operatingKey !== undefined) {
              expect(keys.has(e.operatingKey), `${asset.id}/${e.id}`).toBe(true);
              keyed++;
            }
            if (e.region !== undefined) {
              expect(regions.has(e.region), `${asset.id}/${e.id}`).toBe(true);
              regioned++;
            }
            if (e.kind === "exhaust" || e.kind === "flue" || e.kind === "fan") {
              expect(e.operatingKey, `${asset.id}/${e.id}`).toBeDefined();
              mandatory++;
            }
          }
        }
        return { projection: { assets: assets.length, emitters, keyed, regioned, mandatory } };
      },
    },
  },
});
