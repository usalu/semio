/** 🔄️ Looping clips with continuous rotation: closing keys, whole turns, seam continuity and the validator rule. The subject evaluates and validates the wheel; the oracle recomputes every number analytically with numpy and judges the joints with python-jsonschema.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🔄️continuous-rotation/🔣️.json — the wheel
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { jointOf } from "../../🔨️modules/🧊️volume/🦴️skeleton/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { clipOf, sampleClip } from "../../🔨️modules/🎞️animation/🟦️.ts";
import { validateAsset } from "../../🔨️modules/🗂️catalog/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🔄️continuous-rotation/🔣️.json", import.meta.url), "utf8"));
const wheel = fixture.asset as Asset;
const e: number = fixture.epsilonS;
const angle = (asset: Asset, t: number) => evaluate(asset, { kind: "clip", clip: fixture.clip, timeS: t }).bones[fixture.bone]!.offset.angleDeg;
const velocity = (asset: Asset, t: number) => ({ before: (angle(asset, t) - angle(asset, t - e)) / e, after: (angle(asset, t + e) - angle(asset, t)) / e });
const withWheel = (joint: object): Asset => ({ ...wheel, rig: { ...wheel.rig, bones: wheel.rig.bones.map((b) => (b.id === fixture.bone ? { ...b, joint } : b)) } }) as Asset;
const clone = (asset: Asset): Asset => JSON.parse(JSON.stringify(asset)) as Asset;
const digits = (value: number, places: number): number => (Math.round(value * 10 ** places) / 10 ** places) + 0 || 0;
const codes = (asset: Asset): string[] => validateAsset(asset).map((issue) => issue.code);
const withBone = (asset: Asset, index: number, angleDeg: number): Asset => {
  const copy = clone(asset);
  (copy.clips[0]!.keys[index]!.bones as Record<string, { angleDeg: number }>).wheel!.angleDeg = angleDeg;
  return copy;
};

const schema = JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const ajv = new Ajv({ strict: true });
ajv.addSchema(schema);
const acceptsJoint = ajv.compile({ $ref: schema.$id + "#/$defs/Joint" });

function rotating(joint: object, closingAngle: number): Asset {
  const asset = withWheel(joint);
  const clip = asset.clips[0]!;
  const keys = clip.keys.map((key, index) => ({ ...key, bones: { [fixture.bone]: { twistDeg: index === clip.keys.length - 1 ? closingAngle : fixture.shaft.twistsDeg[index] } } }));
  const poses = asset.poses.map((pose) => ({ ...pose, bones: { [fixture.bone]: { twistDeg: pose.bones[fixture.bone]?.angleDeg ?? 0 } } }));
  return { ...asset, poses, clips: [{ ...clip, keys }, ...asset.clips.slice(1)] } as Asset;
}

function gapVariants() {
  const base = clone(wheel);
  const open = (supports: string[], phases: unknown[]): Asset => ({ ...base, structure: { ...base.structure, supports }, clips: [{ ...base.clips[0]!, contacts: [{ anchor: "foot", fromS: 0, toS: 1 }], phases }, ...base.clips.slice(1)] }) as Asset;
  return {
    gap: open([], []),
    ballistic: open([], [{ id: "flight", fromS: 1, toS: 2, title: { en: "Flight", de: "Flug" }, ballistic: true }]),
    supported: open(["foot"], []),
  };
}

const TIMES = [0, 0.1, 0.37, 0.999, 1, 1.5, 1.9999];

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "two-turns-per-loop": {
      subject: () => {
        const loop = fixture.durationS as number;
        const clip = clipOf(wheel, fixture.clip);
        const at = sampleClip(wheel, clip, 3.25);
        const speed = (fixture.angularSpeedDegS * Math.PI) / 180;
        return {
          projection: {
            issues: codes(wheel),
            cycles: TIMES.map((t) => ({ t, plus: digits(angle(wheel, t + loop) - angle(wheel, t), 6), plusThree: digits(angle(wheel, t + 3 * loop) - angle(wheel, t), 6), minus: digits(angle(wheel, t - loop) - angle(wheel, t), 6) })),
            angles: [0.37, 0.999, 1.5, 2.37].map((t) => ({ t, angleDeg: digits(angle(wheel, t), 6) })),
            seam: [1, 2, 4, 5].map((t) => { const v = velocity(wheel, t); return { t, continuous: Math.abs(v.before - v.after) < fixture.velocityToleranceDegS, afterDegS: digits(v.after, 1) }; }),
            kinematics: [0.999, 1.999, 2, 2.0005, 6.5].map((t) => {
              const state = evaluate(wheel, { kind: "clip", clip: fixture.clip, timeS: t });
              const a = state.kinematics.segmentAccelerations[fixture.bone]!;
              return { t, accelerationMS2: digits(Math.hypot(a.x, a.y), 2), speedMS: digits(Math.hypot(state.kinematics.comVelocity.x, state.kinematics.comVelocity.y), 3), expectedAcceleration: digits(speed * speed * fixture.comRadiusM, 2) };
            }),
            sampled: { differenceDeg: digits(at.offsets[fixture.bone]!.angleDeg - sampleClip(wheel, clip, 1.25).offsets[fixture.bone]!.angleDeg, 6), clipTimeS: digits(at.clipTimeS, 9), timeS: at.timeS },
          },
        };
      },
    },
    "limited-joint-closing": {
      subject: () => ({
        projection: {
          limited: codes(withWheel({ type: "revolute", minDeg: -1000, maxDeg: 1000 })).includes("loop-closing"),
          fraction: codes(withBone(wheel, 2, 700)).includes("loop-closing"),
          turnBack: codes(withBone(wheel, 2, -360)),
        },
      }),
    },
    "unsupported-instant": {
      subject: () => {
        const variants = gapVariants();
        return { projection: Object.fromEntries(Object.entries(variants).map(([name, asset]) => [name, codes(asset).includes("unsupported-instant")])) };
      },
    },
    "continuous-shaft": {
      subject: () => {
        const shaftCase = fixture.shaft;
        const fullTurn = shaftCase.twistsDeg.at(-1);
        const asset = rotating(shaftCase.joint, fullTurn);
        const shaft = asset.rig.bones.find((bone) => bone.id === fixture.bone)!;
        return {
          projection: {
            joint: acceptsJoint(shaftCase.joint),
            boundedJoint: acceptsJoint(shaftCase.boundedJoint),
            incompatible: shaftCase.incompatibleJoints.map((joint: object) => acceptsJoint(joint)),
            issues: codes(asset),
            jointOf: jointOf(shaft, false, true),
            frames: shaftCase.timesS.map((timeS: number) => {
              const bone = evaluate(asset, { kind: "clip", clip: fixture.clip, timeS }).bones[fixture.bone]!;
              const v = bone.frame.v;
              return { timeS, twistDeg: digits(bone.offset.twistDeg, 6), v: [digits(v.x, 6), digits(v.y, 6), digits(v.z, 6)] };
            }),
            partialTurn: codes(rotating(shaftCase.joint, shaftCase.invalidClosingTwistDeg)).includes("loop-closing"),
            bounded: codes(rotating(shaftCase.boundedJoint, fullTurn)).includes("loop-closing"),
          },
        };
      },
    },
    "no-closing-key": {
      subject: () => {
        const open = clone(wheel);
        (open.clips as Asset["clips"][number][])[0] = { ...open.clips[0]!, keys: open.clips[0]!.keys.slice(0, 2) };
        const at = (t: number) => angle(open, t);
        return { projection: { issues: codes(open), seamDeg: digits(at(2 - 1e-9) - at(2 + 1e-9), 5), start: digits(at(0), 6), one: digits(at(1), 6), threeMinusOne: digits(at(3) - at(1), 6) } };
      },
    },
  },
});
