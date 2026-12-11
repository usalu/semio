/** 🎞️ Eases, wrapping, frame numbers, key sampling, tracks, transitions and determinism of clips: the subject is the owned sampler, the oracle answers with three.js, d3-ease and d3-interpolate and with the hand-computed numbers of the fixture.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🎞️clip-sampling/🔣️.json — the vectors
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { easeLinear, easeQuadIn, easeQuadOut } from "d3-ease";
import { interpolateNumber } from "d3-interpolate";
import { MathUtils } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset, Ease } from "../../🧬️schema/🟦️.ts";
import { clipOf, contactsAt, cycleOf, ease, frameAt, phaseAt, sampleClip, sampleTrack, wrapTime } from "../../🔨️modules/🎞️animation/🟦️.ts";
import { samplingAsset } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🎞️clip-sampling/🔣️.json", import.meta.url), "utf8"));
const asset = samplingAsset((JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")) as { asset: Asset }).asset);
const round = (value: number, digits = 10): number => Math.round(value * 10 ** digits) / 10 ** digits;
const close = (actual: number, expected: number, digits: number, label: string): void => assert.ok(Math.abs(actual - expected) < 10 ** -digits / 2, `${label}: ${actual} vs ${expected}`);
const grid = Array.from({ length: 101 }, (_, i) => i / 100);
const libraryEase = (kind: Ease, t: number): number => (kind === "smooth" ? MathUtils.smoothstep(t, 0, 1) : kind === "in" ? easeQuadIn(t) : kind === "out" ? easeQuadOut(t) : kind === "linear" ? easeLinear(t) : t >= 1 ? 1 : 0);
const clamped = (t: number): number => Math.min(1, Math.max(0, t));
const transition = fixture.transition;
const atTransition = (a: Asset, from: string, to: string, durationS: number, timeS: number) => evaluate(a, { kind: "transition", from, to, durationS, timeS });
const passengerAsset = (): Asset => {
  const child = { id: "child", title: { en: "Child", de: "Kind" }, physiology: asset.thermal.body! };
  const bind = (activityMet: number, breathing: string) => ({ passengers: { child: { activityMet, breathing } } });
  return {
    ...asset,
    thermal: { ...asset.thermal, passengers: [child] },
    poses: asset.poses.map((pose) => (pose.id === "stand" ? { ...pose, thermal: { ...pose.thermal, ...bind(1, "rest") } } : pose.id === "carry-bag" ? { ...pose, thermal: { ...pose.thermal, ...bind(3, "run") } } : pose)),
  } as Asset;
};
const passengerAt = (timeS: number) => atTransition(passengerAsset(), "stand", "carry-bag", 1, timeS).thermal.passengers.child!;
const rowsOf = (kinds: readonly Ease[], f: (kind: Ease, t: number) => number) => Object.fromEntries(kinds.map((kind) => [kind, grid.map((t) => round(f(kind, t)))]));
const GRID_EASES = ["smooth", "in", "out", "linear"] as const;
const hermite = (p0: number, p1: number, m0: number, m1: number, u: number): number => (2 * u ** 3 - 3 * u ** 2 + 1) * p0 + (u ** 3 - 2 * u ** 2 + u) * m0 + (-2 * u ** 3 + 3 * u ** 2) * p1 + (u ** 3 - u ** 2) * m1;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "ease-curves": {
      subject: () => ({
        projection: fixture.eases.map(({ ease: kind, t, value }: { ease: Ease; t: number; value: number }) => {
          close(ease(kind, t), value, 12, `${kind}(${t})`);
          return { ease: kind, t, value: round(ease(kind, t)) };
        }),
      }),
      oracle: () => ({ projection: fixture.eases.map(({ ease: kind, t }: { ease: Ease; t: number }) => ({ ease: kind, t, value: round(libraryEase(kind, clamped(t))) })) }),
    },
    "ease-grid": {
      subject: () => {
        for (const t of grid) {
          close(ease("smooth", t), MathUtils.smoothstep(t, 0, 1), 12, "smooth");
          close(ease("in", t), easeQuadIn(t), 12, "in");
          close(ease("out", t), easeQuadOut(t), 12, "out");
          close(ease("linear", t), easeLinear(t), 12, "linear");
        }
        return { projection: rowsOf(GRID_EASES, ease) };
      },
      oracle: () => ({ projection: rowsOf(GRID_EASES, libraryEase) }),
    },
    "wrap-times": {
      subject: () => ({
        projection: fixture.wrap.map(({ t, duration, loop, value }: { t: number; duration: number; loop: boolean; value: number }) => {
          close(wrapTime(t, duration, loop), value, 12, "wrap");
          return { t, duration, loop, value: round(wrapTime(t, duration, loop)) };
        }),
      }),
      oracle: () => ({ projection: fixture.wrap.map(({ t, duration, loop }: { t: number; duration: number; loop: boolean }) => ({ t, duration, loop, value: round(loop ? ((t % duration) + duration) % duration : Math.min(Math.max(t, 0), duration)) })) }),
    },
    "cycle-boundaries": {
      subject: () => ({
        projection: fixture.cycleBoundaries.map(([duration, cycle]: [number, number]) => {
          const boundary = duration * cycle;
          assert.equal(cycleOf(boundary, duration, true), cycle);
          assert.equal(wrapTime(boundary, duration, true), 0);
          assert.equal(cycleOf(boundary - 1e-8, duration, true), cycle - 1);
          assert.equal(cycleOf(boundary + 1e-8, duration, true), cycle);
          return { duration, cycle, atBoundary: cycleOf(boundary, duration, true), wrapped: wrapTime(boundary, duration, true), before: cycleOf(boundary - 1e-8, duration, true), after: cycleOf(boundary + 1e-8, duration, true) };
        }),
      }),
      oracle: () => ({ projection: fixture.cycleBoundaries.map(([duration, cycle]: [number, number]) => ({ duration, cycle, atBoundary: cycle, wrapped: 0, before: cycle - 1, after: cycle })) }),
    },
    "frame-numbers": {
      subject: () => {
        const rows = fixture.frames.map(({ t, fps, frame }: { t: number; fps: number; frame: number }) => {
          assert.equal(frameAt(t, fps), frame);
          return { t, fps, frame: frameAt(t, fps) };
        });
        const sampled = sampleClip(asset, clipOf(asset, "idle-breathing"), 7 / 30).frame;
        assert.equal(sampled, 7);
        return { projection: { rows, sampled } };
      },
      oracle: () => ({ projection: { rows: fixture.frames.map(({ t, fps, frame }: { t: number; fps: number; frame: number }) => ({ t, fps, frame })), sampled: 7 } }),
    },
    "key-offsets": {
      subject: () => ({
        projection: fixture.keySamples.map((s: { clip: string; t: number; bones: Record<string, number>; loadScale?: Record<string, number> }) => {
          const sample = sampleClip(asset, clipOf(asset, s.clip), s.t);
          for (const [bone, deg] of Object.entries(s.bones)) close(sample.offsets[bone]!.angleDeg, deg, 12, bone);
          for (const [id, k] of Object.entries(s.loadScale ?? {})) close(sample.loadScales[id]!, k, 12, id);
          return { clip: s.clip, t: s.t, bones: Object.fromEntries(Object.keys(s.bones).map((bone) => [bone, round(sample.offsets[bone]!.angleDeg)])), loadScale: Object.fromEntries(Object.keys(s.loadScale ?? {}).map((id) => [id, round(sample.loadScales[id]!)])) };
        }),
      }),
      oracle: () => ({
        projection: fixture.keySamples.map((s: { clip: string; t: number; bones: Record<string, number>; loadScale?: Record<string, number> }) => ({
          clip: s.clip,
          t: s.t,
          bones: Object.fromEntries(Object.entries(s.bones).map(([bone, deg]) => [bone, round(deg)])),
          loadScale: Object.fromEntries(Object.entries(s.loadScale ?? {}).map(([id, k]) => [id, round(k)])),
        })),
      }),
    },
    "scalar-tracks": {
      subject: () => ({
        projection: fixture.tracks.map(({ clip, t, target, value }: { clip: string; t: number; target: string; value: number }) => {
          const sample = sampleClip(asset, clipOf(asset, clip), t);
          const actual = target.startsWith("emitter:") ? sample.thermal.emitters[target.slice(8)]! : sample.loadScales[target.slice(5)]!;
          close(actual, value, 12, target);
          return { clip, t, target, value: round(actual) };
        }),
      }),
      oracle: () => ({ projection: fixture.tracks.map(({ clip, t, target, value }: { clip: string; t: number; target: string; value: number }) => ({ clip, t, target, value: round(value) })) }),
    },
    "transition-clamp": {
      subject: () => {
        const { from, to, durationS, atHalf, clampedAfter } = transition;
        const at = (timeS: number) => atTransition(asset, from, to, durationS, timeS);
        const half = at(0.5);
        for (const [bone, deg] of Object.entries(atHalf.bones)) close(half.bones[bone]!.offset.angleDeg, deg as number, 12, bone);
        close(half.thermal.activityMet, atHalf.activityMet, 12, "activity");
        close(half.loads[0]!.fyN, atHalf.loadFyN, 3, "load");
        assert.deepEqual(half.contacts, atHalf.contacts);
        assert.equal(at(-1).bones.torso!.offset.angleDeg, transition.clampedBefore);
        assert.equal(at(5).bones.torso!.offset.angleDeg, -3);
        assert.equal(at(5).clipTimeS, durationS);
        assert.equal(at(5).timeS, 5);
        assert.equal(clampedAfter, 1);
        return {
          projection: {
            bones: Object.fromEntries(Object.keys(atHalf.bones).map((bone) => [bone, round(half.bones[bone]!.offset.angleDeg)])),
            activityMet: round(half.thermal.activityMet),
            loadFyN: round(half.loads[0]!.fyN, 3),
            contacts: half.contacts,
            before: at(-1).bones.torso!.offset.angleDeg,
            after: at(5).bones.torso!.offset.angleDeg,
            clipTimeAfter: at(5).clipTimeS,
            timeAfter: at(5).timeS,
          },
        };
      },
      oracle: () => ({
        projection: {
          bones: Object.fromEntries(Object.entries(transition.atHalf.bones).map(([bone, deg]) => [bone, round(deg as number)])),
          activityMet: round(transition.atHalf.activityMet),
          loadFyN: round(transition.atHalf.loadFyN, 3),
          contacts: transition.atHalf.contacts,
          before: transition.clampedBefore,
          after: -3,
          clipTimeAfter: transition.durationS,
          timeAfter: 5,
        },
      }),
    },
    "passenger-blend": {
      subject: () => {
        assert.ok(Math.abs(passengerAt(0).activityMet - 1) < 1e-12);
        assert.ok(Math.abs(passengerAt(0.5).activityMet - 2) < 1e-12);
        assert.ok(Math.abs(passengerAt(1).activityMet - 3) < 1e-12);
        assert.deepEqual([passengerAt(0.25).breathing, passengerAt(0.75).breathing], ["rest", "run"]);
        assert.deepEqual(evaluate(asset, { kind: "pose", pose: "stand" }).thermal.passengers, {});
        return { projection: { activity: [0, 0.5, 1].map((t) => round(passengerAt(t).activityMet, 12)), breathing: [passengerAt(0.25).breathing, passengerAt(0.75).breathing], carrierless: evaluate(asset, { kind: "pose", pose: "stand" }).thermal.passengers } };
      },
      oracle: () => ({ projection: { activity: [0, 0.5, 1].map((t) => round(interpolateNumber(1, 3)(MathUtils.smoothstep(t, 0, 1)), 12)), breathing: [0.25, 0.75].map((t) => (t < 0.5 ? "rest" : "run")), carrierless: {} } }),
    },
    "phases-contacts": {
      subject: () => {
        const phases = fixture.phases.map(({ clip, t, phase }: { clip: string; t: number; phase: string }) => {
          assert.equal(phaseAt(clipOf(asset, clip), t), phase);
          return { clip, t, phase: phaseAt(clipOf(asset, clip), t) };
        });
        const contacts = fixture.contacts.map(({ clip, t, anchors }: { clip: string; t: number; anchors: string[] }) => {
          assert.deepEqual(contactsAt(clipOf(asset, clip), t), anchors);
          return { clip, t, anchors: contactsAt(clipOf(asset, clip), t) };
        });
        return { projection: { phases, contacts } };
      },
      oracle: () => ({ projection: { phases: fixture.phases.map(({ clip, t, phase }: { clip: string; t: number; phase: string }) => ({ clip, t, phase })), contacts: fixture.contacts.map(({ clip, t, anchors }: { clip: string; t: number; anchors: string[] }) => ({ clip, t, anchors })) } }),
    },
    "deterministic-periodic": {
      subject: () => {
        for (const clip of asset.clips) {
          for (const t of [0, 0.123, 0.5, 0.987]) {
            const a = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
            const b = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t });
            assert.equal(JSON.stringify(a.bones), JSON.stringify(b.bones));
            assert.equal(JSON.stringify(a.kinematics), JSON.stringify(b.kinematics));
            const next = evaluate(asset, { kind: "clip", clip: clip.id, timeS: t + 3 * clip.durationS });
            assert.equal(next.frame, a.frame);
            assert.equal(next.phase, a.phase);
            const advance = (clip.rootMotion === "plant" ? clip.advanceM ?? 0 : 0) * 3;
            for (const id of Object.keys(a.bones)) {
              close(next.bones[id]!.origin.x - a.bones[id]!.origin.x, advance, 6, "advance");
              close(next.bones[id]!.origin.y, a.bones[id]!.origin.y, 6, "height");
              close(next.bones[id]!.angleRad, a.bones[id]!.angleRad, 6, "angle");
            }
          }
        }
        return { projection: { clips: asset.clips.map((clip) => clip.id).sort(), deterministic: true, periodic: true } };
      },
      oracle: () => ({ projection: { clips: asset.clips.map((clip) => clip.id).sort(), deterministic: true, periodic: true } }),
    },
    "load-never-reverses": {
      subject: () => {
        const clip = clipOf(asset, asset.clips[0]!.id);
        const track = { target: "load:overshoot", ease: "smooth" as const, keys: [{ t: 0, v: 0 }, { t: 1, v: 0 }, { t: 2, v: 1 }, { t: 3, v: 1 }] };
        const raw = Array.from({ length: 31 }, (_, i) => sampleTrack(track, i / 10, false, 3)!);
        assert.ok(Math.min(...raw) < 0);
        const probe = { ...clip, loop: false, durationS: 3, tracks: [track] };
        const scales = Array.from({ length: 31 }, (_, i) => sampleClip(asset, probe, i / 10).loadScales["overshoot"]!);
        assert.equal(Math.min(...scales), 0);
        return { projection: { undershoots: Math.min(...raw) < 0, floor: Math.min(...scales) } };
      },
      oracle: () => {
        const curve = Array.from({ length: 11 }, (_, i) => hermite(0, 0, 0, 0.5, i / 10));
        return { projection: { undershoots: Math.min(...curve) < 0, floor: Math.min(...curve.map((value) => Math.max(0, value))) } };
      },
    },
  },
});
