/// <reference path="../🧰️support/mathjs-diff.d.ts" />
/** 🦶️ Subject of the planted-foot root motion of the reference walker; mathjs is the oracle of the verdicts on the sampled positions.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🦶️foot-plant/🔣️.json — the tolerances
 */
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { abs, diff, max, mean, min } from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { clipOf, sampleClip, spanActive } from "../../🔨️modules/🎞️animation/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🦶️foot-plant/🔣️.json", import.meta.url), "utf8"));
const asset = (JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")) as { asset: Asset }).asset;
const clip = clipOf(asset, fixture.clip);
const dt = 1 / fixture.stepsPerSecond;
const total = Math.round(clip.durationS * fixture.cycles * fixture.stepsPerSecond);
const inHandover = (t: number) => fixture.handovers.some((h: { fromS: number; toS: number }) => t >= h.fromS - 1e-9 && t <= h.toS + 1e-9);
const round = (value: number): number => Math.round(value * 1e6) / 1e6;

function plantedSeries(): number[][] {
  const live = new Map<string, number[]>();
  const done: number[][] = [];
  for (let k = 0; k <= total; k++) {
    const t = k * dt + 0.00123;
    const local = t - Math.floor(t / clip.durationS) * clip.durationS;
    const cycle = Math.floor(t / clip.durationS);
    const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
    clip.contacts.forEach((span, index) => {
      const key = `${cycle}:${index}`;
      if (!spanActive(span, local, clip.durationS)) return;
      if (inHandover(local)) {
        if (live.has(key)) done.push(live.get(key)!);
        live.delete(key);
        return;
      }
      live.set(key, [...(live.get(key) ?? []), state.anchors[span.anchor]!.at.x]);
    });
  }
  return [...done, ...live.values()];
}
const rootSeries = (): number[] => Array.from({ length: total + 5 }, (_, i) => sampleClip(asset, clip, (i - 2) * dt + 0.0001).root.x);
const lowestSeries = (): number[] => {
  const lows: number[] = [];
  for (let k = 0; k <= total; k += 7) {
    const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: k * dt + 0.0007 });
    lows.push(Math.min(...state.contacts.map((id) => state.anchors[id]!.at.y)));
  }
  return lows;
};
const seamOf = (): number => sampleClip(asset, clip, clip.durationS - 1e-9).root.x - sampleClip(asset, clip, 0).root.x;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "planted-anchors-hold": {
      subject: () => {
        const held = new Map<string, number>();
        let worst = 0;
        for (let k = 0; k <= total; k++) {
          const t = k * dt + 0.00123;
          const local = t - Math.floor(t / clip.durationS) * clip.durationS;
          const cycle = Math.floor(t / clip.durationS);
          const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
          clip.contacts.forEach((span, index) => {
            const key = `${cycle}:${index}`;
            if (!spanActive(span, local, clip.durationS)) return;
            if (inHandover(local)) {
              held.delete(key);
              return;
            }
            const x = state.anchors[span.anchor]!.at.x;
            if (!held.has(key)) held.set(key, x);
            worst = Math.max(worst, Math.abs(x - held.get(key)!));
          });
        }
        assert.ok(worst < fixture.driftToleranceM);
        return { projection: { drift: round(worst), withinTolerance: worst < fixture.driftToleranceM } };
      },
      oracle: () => {
        const series = plantedSeries();
        const worst = Number(max(...series.map((xs) => Number(max(abs(xs.map((x) => x - xs[0]!)) as number[])))));
        return { projection: { drift: round(worst), withinTolerance: worst < fixture.driftToleranceM } };
      },
    },
    "root-continuous": {
      subject: () => {
        const xs: number[] = [];
        for (let k = -2; k <= total + 2; k++) xs.push(sampleClip(asset, clip, k * dt + 0.0001).root.x);
        let bounded = true;
        for (let k = 2; k < xs.length; k++) bounded &&= Math.abs((xs[k]! - 2 * xs[k - 1]! + xs[k - 2]!) / (dt * dt)) < fixture.maxRootAccelerationMS2;
        assert.ok(bounded);
        const travel = xs[xs.length - 3]! - xs[2]!;
        const speed = travel / (clip.durationS * fixture.cycles);
        assert.ok(Math.abs(speed - clip.advanceM! / clip.durationS) < 0.5 * 10 ** -2);
        const seam = seamOf();
        assert.ok(Math.abs(seam - clip.advanceM!) < fixture.handoverToleranceM);
        return { projection: { accelerationBounded: bounded, speedIsAdvance: Math.abs(speed - clip.advanceM! / clip.durationS) < 0.5 * 10 ** -2, seamIsAdvance: Math.abs(seam - clip.advanceM!) < fixture.handoverToleranceM } };
      },
      oracle: () => {
        const xs = rootSeries();
        const second = diff(diff(xs)) as number[];
        const bounded = Number(max(abs(second.map((value) => value / (dt * dt))) as number[])) < fixture.maxRootAccelerationMS2;
        const speed = Number(mean(diff(xs.slice(2, xs.length - 2)) as number[])) / dt;
        const seam = seamOf();
        return { projection: { accelerationBounded: bounded, speedIsAdvance: Number(abs(speed - clip.advanceM! / clip.durationS)) < 0.5 * 10 ** -2, seamIsAdvance: Number(abs(seam - clip.advanceM!)) < fixture.handoverToleranceM } };
      },
    },
    "lowest-on-ground": {
      subject: () => {
        const lows = lowestSeries();
        for (const lowest of lows) assert.ok(Math.abs(lowest) < fixture.groundToleranceM);
        return { projection: { samples: lows.length, onGround: lows.every((lowest) => Math.abs(lowest) < fixture.groundToleranceM) } };
      },
      oracle: () => {
        const lows = lowestSeries();
        return { projection: { samples: lows.length, onGround: Number(max(abs(lows) as number[])) < fixture.groundToleranceM && Number(min(lows)) > -fixture.groundToleranceM } };
      },
    },
  },
});
