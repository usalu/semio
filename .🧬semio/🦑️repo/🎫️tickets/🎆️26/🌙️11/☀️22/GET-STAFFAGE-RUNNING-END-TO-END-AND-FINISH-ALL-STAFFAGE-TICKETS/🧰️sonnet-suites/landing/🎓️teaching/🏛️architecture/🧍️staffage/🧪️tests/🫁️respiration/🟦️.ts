/** 🫁️ Subject of the respiration: the owned flow, phase, lung volume, routing, chest motion and respiratory heat against the scipy, CoolProp and ledger oracle in `🐍️.py`.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🫁️respiration/🔣️.json — the stored oracle values
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import fixture from "../../🧫️fixtures/🫁️respiration/🔣️.json" with { type: "json" };
import { SCENARIOS } from "../../🧫️fixtures/💨️transport/🟦️.ts";
import { exhaledVolumeM3, respirationOffsets, respirationState, respiratoryHeat, routeShares } from "../../🔨️modules/💨️transport/🫁️respiration/🟦️.ts";

const human = SCENARIOS.assets.human;
const resp = human.thermal.respiration!;
const at = (pose: string, timeS: number) => ({ kind: "pose", pose, timeS }) as const;
const clip = (name: string, timeS: number) => ({ kind: "clip", clip: name, timeS }) as const;
const round = (value: number, digits: number): number => Math.round(value * 10 ** digits) / 10 ** digits;
const state = (query: ReturnType<typeof at> | ReturnType<typeof clip>) => respirationState(human, query)!;
const expected = fixture.expected as unknown as Record<string, { inhaleL: number; exhaleL: number; coolprop: { sensibleW: number; latentW: number; dryAirKgS: number }; ashrae: { sensibleW: number; latentW: number } }>;

function integrate(f: (t: number) => number, a: number, b: number, n: number): number {
  const h = (b - a) / n;
  let s = f(a) + f(b);
  for (let i = 1; i < n; i++) s += f(a + i * h) * (i % 2 === 0 ? 2 : 4);
  return (s * h) / 3;
}

const near = (a: number, b: number, digits: number): boolean => Math.abs(a - b) < 10 ** -digits / 2;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "flow-integral": {
      subject: () => ({
        projection: resp.patterns.map((pattern) => {
          const period = 60 / pattern.rateBpm;
          const flow = (t: number) => respirationState(human, at(pattern.id, t))!.flowM3S;
          const exhale = integrate((t) => Math.max(0, flow(t)), 0, period, 40000) * 1000;
          const inhale = integrate((t) => Math.max(0, -flow(t)), 0, period, 40000) * 1000;
          const e = expected[pattern.id]!;
          return {
            id: pattern.id,
            exhaleL: round(exhale, 3),
            inhaleL: round(inhale, 3),
            exhaledVolumeL: round(exhaledVolumeM3(human, at(pattern.id, 0), 0, period) * 1000, 9),
            tidalEqualsIntegral: near(exhale, pattern.tidalVolumeL, 3) && near(inhale, pattern.tidalVolumeL, 3),
            fixtureAgrees: Math.abs(e.exhaleL - pattern.tidalVolumeL) < 1e-10 && Math.abs(e.inhaleL - pattern.tidalVolumeL) < 1e-10,
          };
        }),
      }),
    },
    "interval-volumes": {
      subject: () => {
        let sum = 0;
        for (let k = 0; k < 14 * 30; k++) sum += exhaledVolumeM3(human, clip("switch", 0), k / 30, (k + 1) / 30);
        return { projection: { sumL: round(sum * 1000, 9) } };
      },
    },
    "lung-volume": {
      subject: () => {
        const pattern = resp.patterns[0]!;
        const period = 60 / pattern.rateBpm;
        const plateau = respirationState(human, at("rest", period * 0.4))!;
        let derivative = true;
        for (let t = 0.01; t < period * 3; t += 0.0137) {
          const a = respirationState(human, at("rest", t - 1e-6))!;
          const b = respirationState(human, at("rest", t + 1e-6))!;
          derivative &&= Math.abs((b.volumeL - a.volumeL) / 1000 / 2e-6 + respirationState(human, at("rest", t))!.flowM3S) < 2e-7;
        }
        return {
          projection: {
            startL: respirationState(human, at("rest", 0))!.volumeL,
            endL: round(respirationState(human, at("rest", period - 1e-9))!.volumeL, 6),
            plateauPhase: plateau.phase,
            plateauL: round(plateau.volumeL, 9),
            derivativeIsMinusFlow: derivative,
          },
        };
      },
    },
    "pattern-change": {
      subject: () => {
        let previous = state(clip("switch", 0));
        const changes: number[] = [];
        let monotone = true;
        let rateBounded = true;
        let latched = true;
        for (let t = 0.001; t < 30; t += 0.001) {
          const s = state(clip("switch", t));
          monotone &&= s.cycles >= previous.cycles;
          rateBounded &&= s.cycles - previous.cycles < (Math.max(s.rateBpm, previous.rateBpm) / 60) * 0.001 * 1.0001 + 1e-9;
          if (s.pattern !== previous.pattern) {
            changes.push(t);
            latched &&= s.cycles % 1 < 0.01;
          }
          previous = s;
        }
        return { projection: { monotone, rateBounded, latchedAtBreathBoundary: latched, changesAtS: changes.map((t) => Math.round(t)) } };
      },
    },
    "cycle-integral": {
      subject: () => {
        const total = integrate((t) => state(clip("switch", t)).rateBpm / 60, 0, 30, 60000);
        const cycles = state(clip("switch", 30)).cycles;
        return { projection: { withinTolerance: Math.abs(total - cycles) < 0.02, cyclesAt30: round(cycles, 9) } };
      },
    },
    "loop-continuation": {
      subject: () => {
        let previous = state(clip("walk", 0)).cycles;
        let monotone = true;
        let rateBounded = true;
        for (let t = 0.01; t < 40; t += 0.01) {
          const c = state(clip("walk", t)).cycles;
          monotone &&= c >= previous;
          rateBounded &&= c - previous < (30 / 60) * 0.01 + 1e-9;
          previous = c;
        }
        return { projection: { monotone, rateBounded, cyclesAbove5: previous > 5, cyclesAtEnd: round(previous, 6) } };
      },
    },
    "route-shares": {
      subject: () => ({
        projection: {
          rest: routeShares(resp, resp.patterns[0]!),
          active: routeShares(resp, resp.patterns[1]!),
          mixed: routeShares(resp, resp.patterns[2]!),
          withoutNoseEmitter: routeShares({ ...resp, noseEmitter: undefined }, resp.patterns[0]!),
        },
      }),
    },
    "chest-motion": {
      subject: () => {
        const full = state(at("rest", 0.4 * 5));
        const offsets = respirationOffsets(human, full);
        const running = state(at("active", 0.4 * 2));
        const empty = respirationOffsets(human, state(at("rest", 0))).chest!;
        return {
          projection: {
            fullVolumeL: round(full.volumeL, 9),
            chest: { angleDeg: round(offsets.chest!.angleDeg, 9), dy: round(offsets.chest!.dy, 9) },
            abdomenDy: round(offsets.abdomen!.dy, 9),
            runningVolumeL: round(running.volumeL, 9),
            runningChestAngleDeg: round(respirationOffsets(human, running).chest!.angleDeg, 9),
            emptyChest: { angleDeg: empty.angleDeg, dy: empty.dy },
          },
        };
      },
    },
    "no-respiration": { subject: () => ({ projection: { machineState: respirationState(SCENARIOS.assets.machine, { kind: "pose", pose: "idle" }) } }) },
    "respiratory-heat": {
      subject: () =>
        ({
          projection: resp.patterns.map((pattern) => {
            const env = { ...human.thermal.environment, ...fixture.heat.environment };
            const ours = respiratoryHeat(resp, pattern, env);
            const e = expected[pattern.id]!;
            const rel = (a: number, b: number) => Math.abs(a / b - 1);
            return {
              id: pattern.id,
              coolpropWithin: rel(ours.sensibleW, e.coolprop.sensibleW) < fixture.tolerances.heatRel && rel(ours.latentW, e.coolprop.latentW) < fixture.tolerances.heatRel && rel(ours.dryAirKgS, e.coolprop.dryAirKgS) < fixture.tolerances.heatRel,
              ashraeWithin: pattern.id === "rest" ? rel(ours.sensibleW, e.ashrae.sensibleW) < fixture.tolerances.ashraeSensibleRel && rel(ours.latentW, e.ashrae.latentW) < fixture.tolerances.ashraeLatentRel : null,
            };
          }),
        }) as { projection: unknown },
    },
    "passenger-patterns": {
      subject: () => {
        const carrier = SCENARIOS.assets.carrier;
        const q = (pose: string, t: number) => ({ kind: "pose", pose, timeS: t }) as const;
        const primary = respirationState(carrier, q("rest", 1.3))!;
        const toddler = respirationState(carrier, q("rest", 1.3), "toddler")!;
        return {
          projection: {
            primaryRateBpm: primary.rateBpm,
            toddlerRateBpm: toddler.rateBpm,
            toddlerTidalL: toddler.tidalVolumeL,
            toddlerCycles: round(toddler.cycles, 9),
            cryingToddlerPattern: respirationState(carrier, q("crying", 1.3), "toddler")!.pattern,
            cryingPrimaryPattern: respirationState(carrier, q("crying", 1.3))!.pattern,
            unknownSubject: respirationState(carrier, q("rest", 1), "nobody"),
          },
        };
      },
    },
    "passenger-volumes": {
      subject: () => {
        const carrier = SCENARIOS.assets.carrier;
        const q = { kind: "pose", pose: "rest", timeS: 0 } as const;
        return { projection: { toddlerL: round(exhaledVolumeM3(carrier, q, 0, 2.5, "toddler") * 1000, 9), primaryL: round(exhaledVolumeM3(carrier, q, 0, 5) * 1000, 9) } };
      },
    },
  },
});
