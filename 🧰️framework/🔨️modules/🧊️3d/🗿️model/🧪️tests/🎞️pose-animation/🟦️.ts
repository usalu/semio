/** 🎞️ Pose and animation: clip sampling against three's keyframe interpolants (linear, discrete, quaternion slerp), looping, joint limits clamped and reported with three's Quaternion as oracle. */
import { Euler, Quaternion, QuaternionKeyframeTrack, VectorKeyframeTrack, InterpolateDiscrete, InterpolateLinear, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import { poseModel, sampleMaterials, validateModel } from "../../🟦️.ts";
import type { ModelDocument } from "../../🧬️schema/🟦️.ts";
import { fixture } from "../🧰️support/🟦️.ts";

const data = fixture("🎞️pose-animation");
const doc = data.document as ModelDocument;
const tol = data.tolerance;
const angleY = (q: number[]) => 2 * Math.atan2(q[1]!, q[3]!);
const rot = (axis: number[], a: number): number[] => new Quaternion().setFromAxisAngle(new Vector3(...(axis as [number, number, number])), a).toArray();
const withPose = (id: string, nodes: Record<string, unknown>): ModelDocument => ({ ...doc, poses: [{ id, title: { en: id, de: id }, nodes }] }) as ModelDocument;

describe("animation sampling", () => {
  for (const s of data.samples) {
    it(`${s.animation} at ${s.timeS}`, () => {
      const pose = poseModel(doc, { animation: s.animation, timeS: s.timeS });
      expect(Math.abs(angleY(pose.local.arm!.rotation) - s.armAngleY)).toBeLessThan(tol);
      expect(Math.abs(pose.local.slider!.translation[0] - s.sliderX)).toBeLessThan(tol);
      const tip = pose.world.tip!;
      expect(Math.abs(tip[12]! - Math.cos(s.armAngleY))).toBeLessThan(tol);
      expect(Math.abs(tip[14]! + Math.sin(s.armAngleY))).toBeLessThan(tol);
      expect(pose.issues.map((i) => i.code)).toEqual(s.issues);
      const colour = sampleMaterials(doc, s.animation, s.timeS).skin!.baseColor!;
      colour.forEach((v, k) => expect(Math.abs(v - s.baseColor[k])).toBeLessThan(tol));
    });
  }

  it("matches three's keyframe interpolants", () => {
    const wave = doc.animations.find((a) => a.id === "wave")!;
    const [arm, slider, colour] = wave.tracks;
    const timesOf = (track: (typeof wave.tracks)[number]): number[] => track.keys.map((key) => wave.times[key]!);
    const q = (new QuaternionKeyframeTrack(".quaternion", timesOf(arm!), arm!.values as number[]) as any).createInterpolant();
    const step = (new VectorKeyframeTrack(".position", timesOf(slider!), slider!.values as number[], InterpolateDiscrete) as any).createInterpolant();
    const lerp = new VectorKeyframeTrack(".color", timesOf(colour!), (colour!.values as number[]).filter((_, i) => i % 4 !== 3), InterpolateLinear);
    expect(lerp.getValueSize()).toBe(3);
    for (const t of [0, 0.25, 0.5, 0.75, 1, 1.3, 1.9]) {
      const pose = poseModel(doc, { animation: "wave", timeS: t });
      const expected = q.evaluate(t);
      const got = pose.local.arm!.rotation;
      const dot = expected[0]! * got[0] + expected[1]! * got[1] + expected[2]! * got[2] + expected[3]! * got[3];
      expect(Math.abs(Math.abs(dot) - 1)).toBeLessThan(1e-6);
      expect(Math.abs(pose.local.slider!.translation[0] - step.evaluate(t)[0]!)).toBeLessThan(1e-6);
      expect(Math.abs(sampleMaterials(doc, "wave", t).skin!.baseColor![0]! - (lerp as any).createInterpolant().evaluate(t)[0]!)).toBeLessThan(1e-6);
    }
  });

  it("accumulates only opted-in loop translation across positive and negative cycles", () => {
    const v = data.cycleTravel;
    const channel = { target: { node: "root", path: "translation" }, interpolation: "linear", keys: [0, 1], values: v.values, cycleTranslation: v.delta } as const;
    const animation = { id: "travel", title: { en: "Travel", de: "Reise" }, durationS: v.durationS, loop: true, times: [0, v.durationS], tracks: [channel], events: [] } as const;
    const moving = { ...doc, animations: [animation] } as ModelDocument;
    const track = new VectorKeyframeTrack(".position", [0, v.durationS], v.values).createInterpolant();
    for (const timeS of v.timesS) {
      const cycle = Math.floor(timeS / v.durationS);
      const phase = timeS - cycle * v.durationS;
      const expected = new Vector3().fromArray(track.evaluate(phase)).addScaledVector(new Vector3(...v.delta), cycle);
      const world = poseModel(moving, { animation: "travel", timeS }).world.root!;
      expect(new Vector3(world[12]!, world[13]!, world[14]!).distanceTo(expected)).toBeLessThan(1e-6);
    }
    for (const durationS of v.seamDurationsS) {
      const timed = { ...moving, animations: [{ ...animation, durationS, times: [0, durationS] }] } as ModelDocument;
      for (const offset of [-1e-8, 0, 1e-8]) {
        const timeS = 5 * durationS + offset;
        const expected = new Vector3(...v.delta).multiplyScalar(timeS / durationS);
        const world = poseModel(timed, { animation: "travel", timeS }).world.root!;
        expect(new Vector3(world[12]!, world[13]!, world[14]!).distanceTo(expected)).toBeLessThan(1e-8);
      }
    }
    for (const [durationS, cycle] of v.boundaryCases) {
      const timed = { ...moving, animations: [{ ...animation, durationS, times: [0, durationS] }] } as ModelDocument;
      for (const offset of [-1e-8, 0, 1e-8]) {
        const timeS = cycle * durationS + offset;
        const world = poseModel(timed, { animation: "travel", timeS }).world.root!;
        const expected = new Vector3(...v.delta).multiplyScalar(timeS / durationS);
        expect(new Vector3(world[12]!, world[13]!, world[14]!).distanceTo(expected)).toBeLessThan(1e-8);
      }
    }
    const invalid = { ...moving, animations: [{ ...animation, loop: false }] } as ModelDocument;
    const issue = validateModel(invalid).find((candidate) => candidate.path.endsWith("/cycleTranslation"))!;
    expect(issue.code).toBe("bad-track");
    expect(issue.message.en.length).toBeGreaterThan(0);
    expect(issue.message.de.length).toBeGreaterThan(0);
    const stationary = { ...moving, animations: [{ ...animation, tracks: [{ ...channel, cycleTranslation: undefined }] }] } as ModelDocument;
    expect(poseModel(stationary, { animation: "travel", timeS: 2 }).world.root![12]).toBe(0);
  });

  it("returns the rest pose without selector and rejects unknown ids", () => {
    const rest = poseModel(doc);
    expect(rest.world.tip![12]).toBe(1);
    expect(() => poseModel(doc, "ghost")).toThrow();
    expect(() => poseModel(doc, { animation: "ghost", timeS: 0 })).toThrow();
  });
});

describe("joint limits", () => {
  const j = data.joints;
  it("clamps a revolute joint and reports it", () => {
    const pose = poseModel(withPose("p", { arm: { rotation: rot([0, 1, 0], j.armBeyondLimit.angleY) } }), "p");
    expect(Math.abs(angleY(pose.local.arm!.rotation) - j.armBeyondLimit.clampedAngleY)).toBeLessThan(tol);
    expect(pose.issues.map((i) => [i.code, i.path])).toEqual([["joint-limit", "/nodes/1/joint"]]);
  });
  it.each(j.wrapped)("retains valid rotation outside the principal turn for $kind", ({ node, kind, axis, minRad, maxRad, angleRad }) => {
    const expected = new Quaternion().setFromAxisAngle(new Vector3(...(axis as [number, number, number])), angleRad);
    const posed = withPose("p", { [node]: { rotation: expected.toArray() } });
    const asset: ModelDocument = {
      ...posed,
      nodes: posed.nodes.map((bone) => bone.id !== node ? bone : {
        ...bone,
        joint: kind === "revolute" ? { type: kind, axis, min: minRad, max: maxRad } : { type: "spherical", axis, twistMin: minRad, twistMax: maxRad },
      }),
    };
    const pose = poseModel(asset, "p");
    const actual = new Quaternion().fromArray(pose.local[node]!.rotation);
    expect(Math.abs(actual.dot(expected))).toBeCloseTo(1, 9);
    expect(pose.issues).toEqual([]);
  });
  it("drops swing of a revolute joint", () => {
    const pose = poseModel(withPose("p", { arm: { rotation: rot([1, 0, 0], 0.3) } }), "p");
    expect(pose.issues.map((i) => i.code)).toContain("joint-swing");
    expect(pose.local.arm!.rotation.slice(0, 3).map(Math.abs)).toEqual([0, 0, 0]);
  });
  it("preserves valid coupled ZYX joint angles and clamps only outside the authored limits", () => {
    const vector = data.eulerJoints;
    const node = { ...doc.nodes[0]!, joint: { type: "euler-zyx", axis: [1, 0, 0], minAngles: vector.min, maxAngles: vector.max } };
    const model = { ...doc, nodes: [node, ...doc.nodes.slice(1)] } as ModelDocument;
    const sample = (angles: number[]) => {
      const quaternion = new Quaternion().setFromEuler(new Euler(angles[0], angles[1], angles[2], "ZYX"));
      const pose = { ...model, poses: [{ id: "coupled", title: { en: "Coupled", de: "Gekoppelt" }, nodes: { root: { rotation: quaternion.toArray() } } }] } as ModelDocument;
      return { result: poseModel(pose, "coupled"), quaternion };
    };
    for (const angles of vector.valid) {
      const { result, quaternion } = sample(angles);
      expect(result.issues).toEqual([]);
      expect(Math.abs(new Quaternion(...result.local.root!.rotation).dot(quaternion))).toBeCloseTo(1, 8);
    }
    expect(sample(vector.invalid).result.issues.map((issue) => issue.code)).toContain("joint-limit");
    const g = vector.gimbal;
    const quaternion = new Quaternion().setFromEuler(new Euler(g.angles[0], g.angles[1], g.angles[2], "ZYX"));
    const joint = { type: "euler-zyx", axis: [1, 0, 0], minAngles: g.min, maxAngles: g.max };
    const narrow = { ...doc, nodes: [{ ...doc.nodes[0]!, joint }, ...doc.nodes.slice(1)], poses: [{ id: "lock", title: { en: "Lock", de: "Sperre" }, nodes: { root: { rotation: quaternion.toArray() } } }] } as ModelDocument;
    const locked = poseModel(narrow, "lock");
    expect(locked.issues).toEqual([]);
    expect(Math.abs(new Quaternion(...locked.local.root!.rotation).dot(quaternion))).toBeCloseTo(1, 8);
  });
  it("clamps a prismatic joint on both sides", () => {
    const hi = poseModel(withPose("p", { slider: { translation: [j.sliderBeyondLimit.x, 0.5, 0] } }), "p");
    expect(Math.abs(hi.local.slider!.translation[0] - j.sliderBeyondLimit.clampedX)).toBeLessThan(tol);
    const lo = poseModel(withPose("p", { slider: { translation: [j.sliderBeyondLimit.slideNegative, 0.5, 0] } }), "p");
    expect(Math.abs(lo.local.slider!.translation[0] - j.sliderBeyondLimit.clampedNegativeX)).toBeLessThan(tol);
    expect(hi.issues.map((i) => i.code)).toEqual(["joint-limit"]);
  });
  it("clamps twist and swing cone of a spherical joint", () => {
    const twist = new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), j.ballTwist.twistAboutZ);
    const swing = new Quaternion().setFromAxisAngle(new Vector3(1, 0, 0), j.ballSwing.swingAboutX);
    const q = swing.clone().multiply(twist);
    const pose = poseModel(withPose("p", { ball: { rotation: q.toArray() } }), "p");
    const got = new Quaternion().fromArray(pose.local.ball!.rotation);
    const t = 2 * Math.atan2(got.z, got.w);
    expect(Math.abs(t - j.ballTwist.clampedTwist)).toBeLessThan(1e-9);
    const sw = got.clone().multiply(new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), -t));
    expect(Math.abs(2 * Math.acos(Math.min(1, Math.abs(sw.w))) - j.ballSwing.clampedSwing)).toBeLessThan(1e-9);
    expect(pose.issues.map((i) => i.code)).toEqual(["joint-limit"]);
  });
  it("ignores poses of a fixed joint", () => {
    const pose = poseModel(withPose("p", { locked: { translation: [5, 5, 5] } }), "p");
    expect(pose.local.locked!.translation).toEqual([0, 2, 0]);
    expect(pose.issues.map((i) => i.code)).toEqual(["joint-fixed"]);
  });
});
