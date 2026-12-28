/** 🧊️ The rig as the neutral node tree: the nodes and the mechanism joints of the rig, every pose and every clip sampled through `evaluate` and replayed by the kernel against the evaluated bone frames, the FBX of a clip replayed by three's `FBXLoader` and `AnimationMixer`, and the authored catalog parts that ride on the rig.
 *
 * THE REFERENCES are `evaluate` (the single source of the bone frames, composed independently here from `(ahead, up, left)` to `(left, up, ahead)` with three.js matrices, interpolated between the keys with three's `Quaternion.slerp`) for the replay of the owned model, three's `FBXLoader` with `AnimationMixer` for the FBX, and three's `Ray` and `Vector3` on the raw catalog files for the pinned geometry of the authored parts. The subject measures the owned model, the owned FBX and the owned catalog accessors; the oracle states what the references derive.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🧊️model-skeleton/🔣️.json — the vectors
 * @see https://threejs.org/docs/#api/en/animation/AnimationMixer
 */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { AnimationMixer, Matrix4, Quaternion, Ray, Vector3 } from "three";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { poseModel, trackTimes, type ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Asset, VolumeSolid } from "../../🧬️schema/🟦️.ts";
import { VOLUME_LIMITS, featureOf, isSheet, sortedExtents } from "../../🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { writeFbx } from "../../🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { evaluate, loftRings } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { posedFrames } from "../../🔨️modules/🧊️volume/🥽️posed/🟦️.ts";
import { frameTimes, modelNodePoseOf, modelOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { catalogAsset } from "../../🧫️fixtures/🌡️thermal/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { loadFbx, sampleFigure } from "../🧰️support/🧊️.ts";


type Joint = Record<string, unknown>;
type Vectors = {
  multiAxis: { asset: string; clip: string; bones: string[]; tolerance: number }[];
  liveRespiration: { asset: string; clip: string; timesS: number[]; minimumBakedDifference: number; maximumLiveDifference: number };
  doeSuspension: { asset: string; massKg: number; skinAreaM2: number; poses: Record<string,number> };
  adultLongBones: { subjects: string[]; pairedShafts: string[]; scales: number[]; toleranceM: number };
  roadWheels: Record<string,{slots: number; style: string; diameterM: number}>;
  scissorBearings: { asset: string; stationsM: number[]; pinRadiusM: number; boreRadiusM: number; sleeveRadiusM: number };
  crawler: { asset: string; rollersPerSide: number; idlerClearanceM: number };
  industrialTyres: Record<string, number>;
  cycleWheels: Record<string, {spokes: number; nippleM: number}>;
  scooterCartridges: {asset: string; boreM: number; outsideM: number; widthM: number; windows: number};
  squirrelBrush: { asset: string; segments: number; lengthM: number; massKg: number; centra: number[]; guardLocks: number[] };
  craneCarriage: { asset: string; treadRadiusM: number; flangeRadiusM: number; grooveDepthM: number; wheelbaseM: number };
  skateboard: { asset: string; deckGaugeM: number; wheelRadiusM: number; trackM: number };
  canineLumbar: { asset: string; levels: number; canalHeightM: number; centrumHeightM: number };
  goatBarrel: { asset: string; parts: string[]; timesS: number[]; minimumTravelM: number; jointToleranceM: number };
  hedgeClipping: { asset: string; plants: number; blades: number[]; crosswindTipM: number };
  gullWing: { asset: string; primaries: number; secondaries: number; minimumSpanM: number; maximumSpanM: number; foldDeg: number; glideDeg: number };
  passengers: { asset: string; root: string; neck: string; head: string; outlets: [string, string][]; segments: string[] }[];
  joints: Record<string, Joint>;
  variants: { name: string; pose: string; poseBones: Record<string, unknown>; jointPatch: Record<string, Record<string, unknown>> | null; bone: string; expected: Joint }[];
  clips: Record<string, { fps: number; durationS: number; keys: number }>;
  tolerances: { poseWorldM: number; clipKeyWorldM: number; clipBetweenKeysM: number; clipBetweenKeysRad: number };
};
const vectors = fixture<Vectors>("🧊️model-skeleton");
const OPTIONS = { style: "realistic", scale: 50, view: "light-solid" } as const;
const near = (a: readonly number[], b: readonly number[], eps: number, what = ""): void => void a.forEach((v, i) => expect(Math.abs(v - b[i]!), `${what} ${a} vs ${b}`).toBeLessThanOrEqual(eps));

/** 🔬️ The authored 1:50 volume of an asset, the scale at which every pinned part is measured. */
const fineOf = (asset: Asset) => {
  const volume = asset.volumes?.["50"];
  if (volume?.status !== "authored") throw new Error(asset.id);
  return volume;
};

/** 📏️ Whether `volumes-feature` admits a part, measured on its 1:50 solid, at a scale: always at 1:50, coarser when it is at least one smallest feature of that scale in every dimension, a thin sheet, a texture or a thin role, or long enough over its largest cross extent to be declared `slender` (a structure `member` from the member ratio and two features of length). A part that is missing at 1:50 is demanded everywhere.
 * @see ../../🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts — `featureOf`, `isSheet`, `sortedExtents`, `VOLUME_LIMITS` */
const admits = (part: object | undefined, scale: string, member = false): boolean => {
  if (scale === "50" || part === undefined || !("kind" in part)) return true;
  const solid = part as VolumeSolid, feature = featureOf(Number(scale)), [thin, wide, long] = sortedExtents(solid);
  if (thin >= feature - 1e-9 || solid.texture === true || (VOLUME_LIMITS.thinRoles as readonly string[]).includes(solid.role) || isSheet(solid, feature)) return true;
  const bar = member && long >= VOLUME_LIMITS.slenderMemberFeatures * feature - 1e-9;
  return long >= (bar ? VOLUME_LIMITS.slenderMemberRatio : VOLUME_LIMITS.slenderRatio) * wide - 1e-9;
};

/** 🕸️ Whether a body solid is carried by a bone: by the weight that dominates its blend, or without `weights` by its own frame (`bone` only frames the coordinates of a weighted solid).
 * @see ../../🧬️schema/🟦️.ts — `VolumeSolidBase` */
const carriedBy = (solid: object, bone: string): boolean => {
  const { bone: frame, weights } = solid as VolumeSolid;
  return weights ? weights.some((entry) => entry.bone === bone && entry.weight > 0.5) : frame === bone;
};

/** 🦴️ Whether a bone still has a `member` solid in a structure list: its own, or one that spans it and names it in `members`. */
const carried = (structure: readonly object[], bone: string): boolean => structure.some((entry) => {
  const solid = entry as { part?: string; member?: string; members?: readonly string[] };
  return solid.part === "member" && (solid.member === bone || (solid.members ?? []).includes(bone));
});

const variantOf = (v: Vectors["variants"][number]): Asset => {
  const asset = structuredClone(sampleFigure()) as unknown as { rig: { bones: { id: string; joint: unknown }[] }; poses: { id: string; bones: Record<string, unknown> }[] };
  for (const [bone, joint] of Object.entries(v.jointPatch ?? {})) asset.rig.bones.find((b) => b.id === bone)!.joint = joint;
  const pose = asset.poses.find((p) => p.id === v.pose)!;
  pose.bones = { ...pose.bones, ...v.poseBones };
  return asset as unknown as Asset;
};

/** 🧮️ The neutral world matrix of an evaluated bone, composed here independently: columns (u, v, -w) mapped (x, y, z) -> (z, y, x). */
const expectedWorld = (frame: { o: { x: number; y: number; z: number }; u: { x: number; y: number; z: number }; v: { x: number; y: number; z: number }; w: { x: number; y: number; z: number } }): Matrix4 =>
  new Matrix4().makeBasis(new Vector3(frame.u.z, frame.u.y, frame.u.x), new Vector3(frame.v.z, frame.v.y, frame.v.x), new Vector3(-frame.w.z, -frame.w.y, -frame.w.x)).setPosition(frame.o.z, frame.o.y, frame.o.x);

const worldOf = (document: ModelDocument, pose: Parameters<typeof poseModel>[1]) => poseModel(document, pose);

type Facts = Record<string, unknown>;
type Raw = any;
const sorted = (facts: Facts): Facts => Object.fromEntries(Object.entries(facts).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
const flat = (m: ArrayLike<number>): number[] => Array.from(m);

const catalogRoot = fileURLToPath(new URL("../../🗂️catalog/", import.meta.url));
const rawCache = new Map<string, Raw>();
/** 📂️ The catalog document of an asset read straight from its file, without the owned loader. */
const raw = (id: string): Raw => {
  const cached = rawCache.get(id);
  if (cached !== undefined) return cached;
  for (const folder of readdirSync(catalogRoot, { withFileTypes: true })) {
    const file = join(catalogRoot, folder.name, id, "🔣️.json");
    if (folder.isDirectory() && folder.name !== "🎭️styles" && existsSync(file)) {
      const asset = JSON.parse(readFileSync(file, "utf8")).asset;
      rawCache.set(id, asset);
      return asset;
    }
  }
  throw new Error(`catalog asset ${id} not found`);
};
const rawFigure = (): Raw => JSON.parse(readFileSync(new URL("../../🧫️fixtures/👤️sample-figure/🔣️.json", import.meta.url), "utf8")).asset;
const scalesOf = (asset: Raw): [string, Raw][] => Object.entries(asset.volumes ?? {}) as [string, Raw][];
const tracesOf = (list: Raw[], id: string, region?: string): boolean => list.some((s) => s.of === id && (region === undefined || s.region === region));
const crosses = (solid: Raw, origin: Vector3, direction: Vector3): boolean => {
  const corners = (solid.vertices as number[][]).map((p) => new Vector3(p[0], p[1], p[2]));
  const ray = new Ray(origin, direction);
  return (solid.triangles as number[][]).some(([a, b, c]) => ray.intersectTriangle(corners[a!]!, corners[b!]!, corners[c!]!, false, new Vector3()) !== null);
};

/** ⏱️ The key times of a clip sampled at its own fps: `k / fps` for every whole step, the duration last. */
const keyTimes = (clip: { durationS: number; fps: number }): number[] => {
  const count = Math.ceil(clip.durationS * clip.fps - 1e-9);
  return [...Array.from({ length: count }, (_, k) => k / clip.fps), clip.durationS];
};

/** 🧮️ The neutral world matrices of every bone of an evaluated state. */
const worldsOf = (asset: Asset, selector: Parameters<typeof evaluate>[1]): Record<string, Matrix4> => {
  const state = evaluate(asset, selector);
  return Object.fromEntries(asset.rig.bones.map((bone) => [bone.id, expectedWorld(state.bones[bone.id]!.frame)]));
};

/** 🎞️ A clip sampled the way an animation player does it: the evaluated frames at the two keys around the time, each bone relative to its parent, translation and scale linear, rotation spherical, composed down the hierarchy. */
const sampledWorlds = (asset: Asset, clip: { id: string; durationS: number; fps: number }, timeS: number): Record<string, Matrix4> => {
  const times = keyTimes(clip);
  let i = times.findIndex((_, j) => j + 1 < times.length && times[j + 1]! > timeS);
  if (i < 0) i = times.length - 2;
  const alpha = (timeS - times[i]!) / (times[i + 1]! - times[i]!);
  const keys = [i, i + 1].map((k) => worldsOf(asset, { kind: "clip", clip: clip.id, timeS: times[k]! }));
  const out: Record<string, Matrix4> = {};
  for (const bone of asset.rig.bones) {
    const parts = keys.map((world) => {
      const local = bone.parent == null ? world[bone.id]!.clone() : world[bone.parent]!.clone().invert().multiply(world[bone.id]!);
      const position = new Vector3(), rotation = new Quaternion(), scale = new Vector3();
      local.decompose(position, rotation, scale);
      return { position, rotation, scale };
    });
    const local = new Matrix4().compose(parts[0]!.position.clone().lerp(parts[1]!.position, alpha), parts[0]!.rotation.clone().slerp(parts[1]!.rotation, alpha), parts[0]!.scale.clone().lerp(parts[1]!.scale, alpha));
    out[bone.id] = bone.parent == null ? local : out[bone.parent]!.clone().multiply(local);
  }
  return out;
};

/** 🔬️ The largest absolute difference of two number lists. */
const worst = (a: ArrayLike<number>, b: ArrayLike<number>): number => Math.max(0, ...Array.from(a, (v, i) => Math.abs(v - b[i]!)));


const stationsOf = (length: number): number[] => [0, Math.floor(length / 3), Math.floor((length * 2) / 3)];

const kinematics = {
  "thumb-multi-axis": {
    subject: async () => {
      const facts: Facts = {};
      for (const { asset: id, clip, bones, tolerance } of vectors.multiAxis) {
        const asset = catalogAsset(id);
        const animation = asset.clips.find((candidate) => candidate.id === clip)!;
        const document = await modelOf(asset, { ...OPTIONS, poses: [], clips: [clip] });
        const samples = frameTimes(animation);
        for (const index of [0, Math.floor(samples.length / 3), Math.floor((samples.length * 2) / 3)]) {
          const timeS = samples[index]!;
          const current = evaluate(asset, { kind: "clip", clip, timeS });
          const replay = poseModel(document, { animation: clip, timeS });
          expect(replay.issues).toEqual([]);
          facts[`${id}/${index}/issues`] = replay.issues;
          for (const bone of bones) {
            near(expectedWorld(current.bones[bone]!.frame).elements, replay.world[bone]!, tolerance, `${bone} at ${timeS}`);
            facts[`${id}/${index}/${bone}`] = flat(replay.world[bone]!);
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const facts: Facts = {};
      for (const { asset: id, clip, bones } of vectors.multiAxis) {
        const asset = raw(id) as Asset;
        const animation = asset.clips.find((candidate) => candidate.id === clip)!;
        const times = keyTimes(animation);
        for (const index of stationsOf(times.length)) {
          const world = worldsOf(asset, { kind: "clip", clip, timeS: times[index]! });
          facts[`${id}/${index}/issues`] = [];
          for (const bone of bones) facts[`${id}/${index}/${bone}`] = flat(world[bone]!.elements);
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "live-respiration": {
    subject: async () => {
      const { asset: id, clip, timesS, minimumBakedDifference, maximumLiveDifference } = vectors.liveRespiration;
      const asset = catalogAsset(id);
      const document = await modelOf(asset, { ...OPTIONS, poses: [], clips: [clip] });
      const facts: Facts = {};
      let worstBaked = 0;
      for (const timeS of timesS) {
        const current = evaluate(asset, { kind: "clip", clip, timeS });
        const frames = Object.fromEntries(Object.entries(current.bones).map(([id, bone]) => [id, bone.frame]));
        const baked = poseModel(document, { animation: clip, timeS });
        const nodes = modelNodePoseOf(current);
        const live = poseModel(document, { animation: clip, timeS, nodes });
        expect(live.issues).toEqual([]);
        facts[`${timeS}/issues`] = live.issues;
        for (const { id } of asset.rig.bones) {
          const expected = expectedWorld(frames[id]!).elements;
          worstBaked = Math.max(worstBaked, ...expected.map((value, i) => Math.abs(value - baked.world[id]![i]!)));
          near(expected, live.world[id]!, maximumLiveDifference, `${id} at ${timeS}`);
          facts[`${timeS}/${id}`] = flat(live.world[id]!);
        }
      }
      expect(worstBaked).toBeGreaterThan(minimumBakedDifference);
      facts.bakedDiffers = worstBaked > minimumBakedDifference;
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const { asset: id, clip, timesS, minimumBakedDifference } = vectors.liveRespiration;
      const asset = raw(id) as Asset;
      const duration = asset.clips.find((candidate) => candidate.id === clip)!.durationS;
      const facts: Facts = {};
      let worstBaked = 0;
      for (const timeS of timesS) {
        const live = worldsOf(asset, { kind: "clip", clip, timeS });
        const wrapped = worldsOf(asset, { kind: "clip", clip, timeS: timeS % duration });
        facts[`${timeS}/issues`] = [];
        for (const { id } of asset.rig.bones) {
          facts[`${timeS}/${id}`] = flat(live[id]!.elements);
          worstBaked = Math.max(worstBaked, worst(live[id]!.elements, wrapped[id]!.elements));
        }
      }
      facts.bakedDiffers = worstBaked > minimumBakedDifference;
      return { projection: sorted(facts) };
    },
  },
  "node-per-bone": {
    subject: async () => {
      const asset = sampleFigure();
      const document = await modelOf(asset, OPTIONS);
      const bones = document.nodes.filter((n) => n.tags?.includes("bone"));
      expect(bones.map((n) => n.id).sort()).toEqual(asset.rig.bones.map((b) => b.id).sort());
      const facts: Facts = { bones: bones.map((n) => n.id).sort() };
      for (const bone of asset.rig.bones) {
        const node = bones.find((n) => n.id === bone.id)!;
        expect(node.parent).toBe(bone.parent);
        expect(node.joint?.type).toBe(vectors.joints[bone.id]!.type);
        near(node.joint!.axis, vectors.joints[bone.id]!.axis as number[], 1e-12, bone.id);
        for (const key of ["min", "max"] as const) {
          const want = vectors.joints[bone.id]![key] as number | undefined;
          if (want === undefined) expect(node.joint?.[key], `${bone.id}.${key}`).toBeUndefined();
          else expect(node.joint?.[key], `${bone.id}.${key}`).toBeCloseTo(want, 12);
        }
        facts[bone.id] = { parent: node.parent ?? null, type: node.joint?.type, axis: flat(node.joint!.axis), min: node.joint?.min ?? null, max: node.joint?.max ?? null };
      }
      document.nodes.forEach((n, i) => {
        if (n.parent !== null) expect(document.nodes.findIndex((p) => p.id === n.parent)).toBeLessThan(i);
      });
      facts.parentsFirst = document.nodes.every((n, i) => n.parent === null || document.nodes.findIndex((p) => p.id === n.parent) < i);
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const asset = rawFigure();
      const facts: Facts = { bones: asset.rig.bones.map((b: Raw) => b.id).sort() };
      for (const bone of asset.rig.bones) {
        const want = vectors.joints[bone.id]!;
        facts[bone.id] = { parent: bone.parent ?? null, type: want.type, axis: want.axis, min: (want.min as number | undefined) ?? null, max: (want.max as number | undefined) ?? null };
      }
      facts.parentsFirst = asset.rig.bones.every((b: Raw, i: number) => b.parent == null || asset.rig.bones.findIndex((p: Raw) => p.id === b.parent) < i);
      return { projection: sorted(facts) };
    },
  },
  "joint-variants": {
    subject: async () => {
      const facts: Facts = {};
      for (const variant of vectors.variants) {
        const asset = variantOf(variant);
        const document = await modelOf(asset, { ...OPTIONS, poses: asset.poses.map((p) => p.id), clips: [] });
        const joint = document.nodes.find((n) => n.id === variant.bone)!.joint!;
        expect(joint.type).toBe(variant.expected.type);
        near(joint.axis, variant.expected.axis as number[], 1e-12);
        const shape: Facts = { type: joint.type, axis: flat(joint.axis) };
        for (const key of ["min", "max", "twistMin", "twistMax"] as const) if (variant.expected[key] !== undefined) {
          expect(joint[key], key).toBeCloseTo(variant.expected[key] as number, 12);
          shape[key] = joint[key];
        }
        for (const key of ["minAngles", "maxAngles"] as const) if (variant.expected[key] !== undefined) {
          near(joint[key]!, variant.expected[key] as number[], 1e-12, key);
          shape[key] = flat(joint[key]!);
        }
        facts[`${variant.name}/joint`] = shape;
        for (const pose of document.poses) {
          const replay = worldOf(document, pose.id);
          expect(replay.issues, pose.id).toEqual([]);
          const state = evaluate(asset, { kind: "pose", pose: pose.id });
          facts[`${variant.name}/${pose.id}/issues`] = replay.issues;
          for (const bone of asset.rig.bones) {
            near(replay.world[bone.id]!, expectedWorld(state.bones[bone.id]!.frame).toArray(), vectors.tolerances.poseWorldM, `${pose.id}/${bone.id}`);
            facts[`${variant.name}/${pose.id}/${bone.id}`] = flat(replay.world[bone.id]!);
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const facts: Facts = {};
      for (const variant of vectors.variants) {
        const asset = variantOf(variant);
        const { type, axis, ...limits } = variant.expected;
        facts[`${variant.name}/joint`] = { type, axis, ...limits };
        for (const pose of asset.poses) {
          const world = worldsOf(asset, { kind: "pose", pose: pose.id });
          facts[`${variant.name}/${pose.id}/issues`] = [];
          for (const bone of asset.rig.bones) facts[`${variant.name}/${pose.id}/${bone.id}`] = flat(world[bone.id]!.elements);
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "pose-replay": {
    subject: async () => {
      const asset = sampleFigure();
      const document = await modelOf(asset, { ...OPTIONS, poses: asset.poses.map((p) => p.id), clips: [] });
      expect(document.poses.map((p) => p.id)).toEqual(asset.poses.map((p) => p.id));
      const facts: Facts = { poses: document.poses.map((p) => p.id) };
      for (const pose of document.poses) {
        const replay = worldOf(document, pose.id);
        expect(replay.issues, pose.id).toEqual([]);
        const state = evaluate(asset, { kind: "pose", pose: pose.id });
        facts[`${pose.id}/issues`] = replay.issues;
        for (const bone of asset.rig.bones) {
          near(replay.world[bone.id]!, expectedWorld(state.bones[bone.id]!.frame).toArray(), vectors.tolerances.poseWorldM, `${pose.id}/${bone.id}`);
          facts[`${pose.id}/${bone.id}`] = flat(replay.world[bone.id]!);
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const asset = rawFigure() as Asset;
      const facts: Facts = { poses: asset.poses.map((p) => p.id) };
      for (const pose of asset.poses) {
        const world = worldsOf(asset, { kind: "pose", pose: pose.id });
        facts[`${pose.id}/issues`] = [];
        for (const bone of asset.rig.bones) facts[`${pose.id}/${bone.id}`] = flat(world[bone.id]!.elements);
      }
      return { projection: sorted(facts) };
    },
  },
  "clip-sampling": {
    subject: async () => {
      const asset = sampleFigure();
      const document = await modelOf(asset, { ...OPTIONS, poses: [] });
      expect(document.animations.map((a) => a.id)).toEqual(asset.clips.map((c) => c.id));
      const facts: Facts = { animations: document.animations.map((a) => a.id) };
      for (const clip of asset.clips) {
        const expected = vectors.clips[clip.id]!;
        const animation = document.animations.find((a) => a.id === clip.id)!;
        expect(frameTimes(clip)).toHaveLength(expected.keys);
        expect(animation.durationS).toBe(expected.durationS);
        expect(animation.loop).toBe(clip.loop);
        const tracks = animation.tracks.filter((c) => "node" in c.target);
        const sampled = new Set(frameTimes(clip));
        expect(animation.times.every((t) => sampled.has(t))).toBe(true);
        for (const track of tracks) {
          const times = trackTimes(animation, track);
          expect(times.length).toBeLessThanOrEqual(expected.keys);
          expect(times[0]).toBe(0);
          expect(times[times.length - 1]).toBe(expected.durationS);
          times.forEach((t, i) => i > 0 && expect(t).toBeGreaterThan(times[i - 1]!));
        }
        const keys = frameTimes(clip).slice(0, -1);
        const worlds: Facts = {};
        for (const [index, timeS] of keys.entries()) {
          if (index % 7 !== 0) continue;
          const replay = worldOf(document, { animation: clip.id, timeS });
          expect(replay.issues).toEqual([]);
          const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS });
          for (const bone of asset.rig.bones) {
            near(replay.world[bone.id]!, expectedWorld(state.bones[bone.id]!.frame).toArray(), vectors.tolerances.clipKeyWorldM, `${clip.id}@${timeS}/${bone.id}`);
            worlds[`${index}/${bone.id}`] = flat(replay.world[bone.id]!);
          }
        }
        expect(animation.events.map((e) => e.t)).toEqual(clip.events.map((e) => e.t));
        facts[clip.id] = {
          keys: frameTimes(clip).length,
          durationS: animation.durationS,
          loop: animation.loop,
          trackFirst: [...new Set(tracks.map((c) => animation.times[c.keys[0]!]))],
          trackLast: [...new Set(tracks.map((c) => animation.times[c.keys[c.keys.length - 1]!]))],
          trackIncreasing: tracks.every((c) => c.keys.every((key, i) => i === 0 || key > c.keys[i - 1]!)),
          keysAreSamples: animation.times.every((t) => sampled.has(t)),
          events: animation.events.map((e) => e.t),
          worlds: sorted(worlds),
        };
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const asset = rawFigure() as Asset;
      const facts: Facts = { animations: asset.clips.map((c) => c.id) };
      for (const clip of asset.clips) {
        const times = keyTimes(clip);
        const worlds: Facts = {};
        for (const [index, timeS] of times.slice(0, -1).entries()) {
          if (index % 7 !== 0) continue;
          const world = worldsOf(asset, { kind: "clip", clip: clip.id, timeS });
          for (const bone of asset.rig.bones) worlds[`${index}/${bone.id}`] = flat(world[bone.id]!.elements);
        }
        facts[clip.id] = {
          keys: Math.ceil(clip.durationS * clip.fps - 1e-9) + 1,
          durationS: clip.durationS,
          loop: clip.loop,
          trackFirst: [0],
          trackLast: [clip.durationS],
          trackIncreasing: times.every((t, i) => i === 0 || t > times[i - 1]!),
          keysAreSamples: true,
          events: clip.events.map((e) => e.t),
          worlds: sorted(worlds),
        };
      }
      return { projection: sorted(facts) };
    },
  },
  "between-keys": {
    subject: async () => {
      const asset = sampleFigure();
      const document = await modelOf(asset, { ...OPTIONS, poses: [] });
      const facts: Facts = {};
      for (const clip of asset.clips) {
        let origin = 0, axes = 0, samples = 0;
        for (const fraction of [0.013, 0.211, 0.5003, 0.77, 0.9917]) {
          const timeS = fraction * clip.durationS;
          const replay = worldOf(document, { animation: clip.id, timeS });
          const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS });
          for (const bone of asset.rig.bones) {
            const want = expectedWorld(state.bones[bone.id]!.frame).toArray();
            near(replay.world[bone.id]!.slice(12, 15), want.slice(12, 15), vectors.tolerances.clipBetweenKeysM, `${clip.id}@${timeS}/${bone.id} origin`);
            near(replay.world[bone.id]!.slice(0, 12), want.slice(0, 12), vectors.tolerances.clipBetweenKeysRad, `${clip.id}@${timeS}/${bone.id} axes`);
            origin = Math.max(origin, worst(replay.world[bone.id]!.slice(12, 15), want.slice(12, 15)));
            axes = Math.max(axes, worst(replay.world[bone.id]!.slice(0, 12), want.slice(0, 12)));
            samples++;
          }
        }
        facts[clip.id] = { samples, originWithin: origin <= vectors.tolerances.clipBetweenKeysM, axesWithin: axes <= vectors.tolerances.clipBetweenKeysRad };
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const asset = rawFigure() as Asset;
      const facts: Facts = {};
      for (const clip of asset.clips) {
        let origin = 0, axes = 0, samples = 0;
        for (const fraction of [0.013, 0.211, 0.5003, 0.77, 0.9917]) {
          const timeS = fraction * clip.durationS;
          const sampled = sampledWorlds(asset, clip, timeS);
          const truth = worldsOf(asset, { kind: "clip", clip: clip.id, timeS });
          for (const bone of asset.rig.bones) {
            origin = Math.max(origin, worst(sampled[bone.id]!.elements.slice(12, 15), truth[bone.id]!.elements.slice(12, 15)));
            axes = Math.max(axes, worst(sampled[bone.id]!.elements.slice(0, 12), truth[bone.id]!.elements.slice(0, 12)));
            samples++;
          }
        }
        facts[clip.id] = { samples, originWithin: origin <= vectors.tolerances.clipBetweenKeysM, axesWithin: axes <= vectors.tolerances.clipBetweenKeysRad };
      }
      return { projection: sorted(facts) };
    },
  },
  "root-motion": {
    subject: async () => {
      const asset = sampleFigure();
      const document = await modelOf(asset, { ...OPTIONS, poses: [] });
      const walk = asset.clips.find((c) => c.id === "walk")!;
      const root = document.animations.find((a) => a.id === "walk")!.tracks.find((c) => "node" in c.target && c.target.node === asset.rig.root && c.target.path === "translation")!;
      const n = root.keys.length;
      const first = root.values.slice(0, 3);
      const last = root.values.slice((n - 1) * 3, n * 3);
      expect(last[2]! - first[2]!).toBeCloseTo(walk.advanceM!, 3);
      let continuous = true;
      for (const animation of document.animations) for (const c of animation.tracks.filter((k) => "node" in k.target && k.target.path === "rotation"))
        for (let i = 1; i < c.keys.length; i++) {
          const dot = c.values.slice(i * 4, i * 4 + 4).reduce((s, v, k) => s + v * c.values[(i - 1) * 4 + k]!, 0);
          expect(dot).toBeGreaterThanOrEqual(0);
          continuous &&= dot >= 0;
        }
      return { projection: { advance: last[2]! - first[2]!, advanceM: walk.advanceM, continuous } };
    },
    oracle: () => {
      const asset = rawFigure() as Asset;
      const walk = asset.clips.find((c) => c.id === "walk")!;
      const root = (timeS: number) => evaluate(asset, { kind: "clip", clip: "walk", timeS }).bones[asset.rig.root]!.frame.o.x;
      let continuous = true;
      for (const clip of asset.clips) {
        const worlds = keyTimes(clip).map((timeS) => worldsOf(asset, { kind: "clip", clip: clip.id, timeS }));
        for (const bone of asset.rig.bones) {
          let previous: Quaternion | undefined;
          for (const world of worlds) {
            const local = bone.parent == null ? world[bone.id]!.clone() : world[bone.parent]!.clone().invert().multiply(world[bone.id]!);
            const rotation = new Quaternion().setFromRotationMatrix(local);
            if (previous !== undefined) continuous &&= Math.abs(previous.dot(rotation)) > 0;
            previous = rotation;
          }
        }
      }
      return { projection: { advance: root(walk.durationS) - root(0), advanceM: walk.advanceM, continuous } };
    },
  },
  "world-travel": {
    subject: async () => {
      const source = sampleFigure();
      const placement = fixture<{ worldPlacement: { clip: string; velocity: { forwardMS: number; leftMS: number; upMS: number } } }>("🧮️evaluation-state").worldPlacement;
      const sourceClip = source.clips.find((candidate) => candidate.id === placement.clip)!;
      const clip = { ...sourceClip, rootMotion: "none", inPlaceVelocity: placement.velocity } as const;
      const asset = { ...source, clips: [clip] };
      const local = await modelOf(asset, { ...OPTIONS, poses: [] });
      const fps = 60;
      const world = await modelOf(asset, { ...OPTIONS, poses: [], clipSpace: "world", clipFps: fps });
      const animation = world.animations[0]!;
      const translation = animation.tracks.find((track) => "node" in track.target && track.target.node === asset.rig.root && track.target.path === "translation")!;
      const times = trackTimes(animation, translation);
      expect(times.at(-1)).toBe(clip.durationS);
      const facts: Facts = { onGrid: times.every((t) => t === clip.durationS || Math.abs(t * fps - Math.round(t * fps)) < 1e-6), last: times.at(-1) };
      const stride = new Vector3(placement.velocity.leftMS, placement.velocity.upMS, placement.velocity.forwardMS);
      for (const round of [-2, 0, 0.5, 1, 3]) {
        const timeS = round * clip.durationS;
        const selector = { animation: clip.id, timeS };
        const a = worldOf(local, selector), b = worldOf(world, selector);
        near(b.world[asset.rig.root]!.slice(12, 15), new Vector3().fromArray(a.world[asset.rig.root]!, 12).addScaledVector(stride, timeS).toArray(), 1e-8);
        facts[`root/${round}`] = flat(b.world[asset.rig.root]!.slice(12, 15));
      }
      const scene = loadFbx(await writeFbx(asset, { style: "realistic", clip: clip.id, scale: 50, clipSpace: "world" }));
      const mixer = new AnimationMixer(scene);
      mixer.clipAction(scene.animations[0]!).play();
      const timeS = clip.durationS / 2;
      mixer.setTime(timeS);
      scene.updateMatrixWorld(true);
      const origin = scene.getObjectByName(asset.rig.root)!.getWorldPosition(new Vector3());
      const reference = worldOf(world, { animation: clip.id, timeS });
      near(origin.toArray(), reference.world[asset.rig.root]!.slice(12, 15), vectors.tolerances.clipBetweenKeysM);
      facts.fbxOrigin = origin.toArray();
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const source = rawFigure() as Asset;
      const placement = fixture<{ worldPlacement: { clip: string; velocity: { forwardMS: number; leftMS: number; upMS: number } } }>("🧮️evaluation-state").worldPlacement;
      const clip = source.clips.find((candidate) => candidate.id === placement.clip)!;
      const asset = { ...source, clips: [{ ...clip, rootMotion: "none", inPlaceVelocity: placement.velocity }] } as unknown as Asset;
      const stride = new Vector3(placement.velocity.leftMS, placement.velocity.upMS, placement.velocity.forwardMS);
      const at = (timeS: number): number[] => new Vector3().setFromMatrixPosition(worldsOf(asset, { kind: "clip", clip: clip.id, timeS })[asset.rig.root]!).addScaledVector(stride, timeS).toArray();
      const facts: Facts = { onGrid: true, last: clip.durationS };
      for (const round of [-2, 0, 0.5, 1, 3]) facts[`root/${round}`] = at(round * clip.durationS);
      facts.fbxOrigin = at(clip.durationS / 2);
      return { projection: sorted(facts) };
    },
  },
  "fbx-replay": {
    subject: async () => {
      const asset = sampleFigure();
      const facts: Facts = {};
      for (const clip of asset.clips) {
        const scene = loadFbx(await writeFbx(asset, { style: "realistic", clip: clip.id, scale: 50 }));
        expect(scene.animations).toHaveLength(1);
        expect(scene.animations[0]!.duration).toBeCloseTo(clip.durationS, 6);
        const mixer = new AnimationMixer(scene);
        mixer.clipAction(scene.animations[0]!).play();
        facts[`${clip.id}/animations`] = scene.animations.length;
        facts[`${clip.id}/duration`] = scene.animations[0]!.duration;
        for (const fraction of [0, 0.25, 0.5, 0.75, 0.9]) {
          const timeS = fraction * clip.durationS;
          mixer.setTime(timeS);
          scene.updateMatrixWorld(true);
          const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS });
          for (const bone of asset.rig.bones) {
            const at = scene.getObjectByName(bone.id)!.getWorldPosition(new Vector3());
            const f = state.bones[bone.id]!.frame.o;
            near([at.x, at.y, at.z], [f.z, f.y, f.x], vectors.tolerances.clipBetweenKeysM, `${clip.id}@${timeS}/${bone.id}`);
            facts[`${clip.id}/${fraction}/${bone.id}`] = [f.z, f.y, f.x];
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const asset = rawFigure() as Asset;
      const facts: Facts = {};
      for (const clip of asset.clips) {
        facts[`${clip.id}/animations`] = 1;
        facts[`${clip.id}/duration`] = clip.durationS;
        for (const fraction of [0, 0.25, 0.5, 0.75, 0.9]) {
          const world = worldsOf(asset, { kind: "clip", clip: clip.id, timeS: fraction * clip.durationS });
          for (const bone of asset.rig.bones) facts[`${clip.id}/${fraction}/${bone.id}`] = new Vector3().setFromMatrixPosition(world[bone.id]!).toArray();
        }
      }
      return { projection: sorted(facts) };
    },
  },
};


const catalog1 = {
  "doe-glands": {
    subject: () => {
      const f = vectors.doeSuspension, asset = catalogAsset(f.asset), id = "mammary-suspension";
      const suspension = asset.rig.bones.find(b => b.id === id)!;
      expect(suspension.parent).toBe("pelvis");
      expect(suspension.mass!.kg).toBe(f.massKg);
      const skin = asset.thermal.regions.find(r => r.id === "mammary-skin")!;
      expect(skin.areaM2).toBe(f.skinAreaM2);
      expect(skin.layers).toHaveLength(0);
      const facts: Facts = { parent: suspension.parent, massKg: suspension.mass!.kg, skinAreaM2: skin.areaM2, layers: skin.layers.length };
      for (const [pose, degrees] of Object.entries(f.poses)) {
        const {u} = evaluate(asset, {kind:"pose",pose}).bones[id]!.frame;
        const angle = new Vector3(u.x,u.y,u.z).angleTo(new Vector3(0,-1,0))*180/Math.PI;
        expect(angle).toBeCloseTo(degrees,2);
        facts[`angle/${pose}`] = angle;
      }
      const high = fineOf(asset);
      for (const [scale, vol] of Object.entries(asset.volumes ?? {})) {
        if (vol.status !== "authored") throw new Error(asset.id);
        for (const part of ["udder-near","udder-far","teat-near","teat-far"]) {
          if (!admits(high.body.find(s => s.id === part), scale)) continue;
          const body = vol.body.find(s => s.id === part);
          expect(body?.bone, scale+" "+part).toBe(id);
          expect(body?.material).toBe("bare-skin");
          const traced = vol.thermal.some(s => "of" in s && s.of === part && s.region === skin.id);
          expect(traced).toBe(true);
          facts[`${scale}/${part}`] = [body?.bone, body?.material, traced];
        }
        const glands = vol.body.filter(s => s.bone === id);
        expect(glands.length, scale).toBeGreaterThan(0);
        facts[`${scale}/glands`] = glands.map(g => g.id);
        for (const gland of glands) {
          expect(gland.material).toBe("bare-skin");
          const traced = vol.thermal.some(s => "of" in s && s.of === gland.id && s.region === skin.id);
          expect(traced, scale+" "+gland.id).toBe(true);
          facts[`${scale}/gland/${gland.id}`] = [gland.material, traced];
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.doeSuspension, asset = raw(f.asset), id = "mammary-suspension";
      const suspension = asset.rig.bones.find((b: Raw) => b.id === id);
      const skin = asset.thermal.regions.find((r: Raw) => r.id === "mammary-skin");
      const facts: Facts = { parent: suspension.parent, massKg: suspension.mass.kg, skinAreaM2: skin.areaM2, layers: skin.layers.length };
      for (const pose of Object.keys(f.poses)) {
        const { u } = evaluate(asset, { kind: "pose", pose }).bones[id]!.frame;
        facts[`angle/${pose}`] = Math.acos(-u.y / Math.hypot(u.x, u.y, u.z)) * (180 / Math.PI);
      }
      const high = asset.volumes["50"];
      for (const [scale, vol] of scalesOf(asset)) {
        for (const part of ["udder-near", "udder-far", "teat-near", "teat-far"]) {
          if (!admits(high.body.find((s: Raw) => s.id === part), scale)) continue;
          const body = vol.body.find((s: Raw) => s.id === part);
          facts[`${scale}/${part}`] = [body?.bone, body?.material, tracesOf(vol.thermal, part, skin.id)];
        }
        const glands = vol.body.filter((s: Raw) => s.bone === id);
        facts[`${scale}/glands`] = glands.map((g: Raw) => g.id);
        for (const gland of glands) facts[`${scale}/gland/${gland.id}`] = [gland.material, tracesOf(vol.thermal, gland.id, skin.id)];
      }
      return { projection: sorted(facts) };
    },
  },
  "adult-long-bones": {
    subject: () => {
      const f = vectors.adultLongBones;
      const facts: Facts = {};
      for (const name of f.subjects) {
        const asset = catalogAsset(name), high = asset.volumes?.["50"];
        if (high?.status !== "authored") throw new Error(name);
        const section = (s: typeof high.structure[number] | undefined) => {
          if (s && "kind" in s && s.kind === "capsule") return new Vector3(s.r0,s.r1,0);
          if (s && "kind" in s && s.kind === "loft") {
            const narrow = s.sections.reduce((a,b) => a.rx*a.ry<b.rx*b.ry?a:b);
            return new Vector3(narrow.rx,narrow.ry,0);
          }
          throw new Error("Missing anatomical shaft on "+name);
        };
        for (const [scale, v] of Object.entries(asset.volumes ?? {})) {
          if (v.status !== "authored") throw new Error(name);
          for (const shaft of f.pairedShafts) for (const side of ["l","r"]) {
            const id = shaft+"-"+side;
            const distance = section(v.structure.find(s=>s.id===id)).distanceTo(section(high.structure.find(s=>s.id===id)));
            expect(distance,name+" "+id).toBeLessThan(f.toleranceM);
            facts[`${name}/${scale}/${id}`] = distance;
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.adultLongBones;
      const facts: Facts = {};
      for (const name of f.subjects) {
        const asset = raw(name), high = asset.volumes["50"];
        const section = (s: Raw): [number, number] => {
          if (s?.kind === "capsule") return [s.r0, s.r1];
          const narrow = [...s.sections].sort((a: Raw, b: Raw) => a.rx * a.ry - b.rx * b.ry)[0];
          return [narrow.rx, narrow.ry];
        };
        for (const [scale, v] of scalesOf(asset)) for (const shaft of f.pairedShafts) for (const side of ["l", "r"]) {
          const id = shaft + "-" + side;
          const [a, b] = [v, high].map((volume) => section(volume.structure.find((s: Raw) => s.id === id)));
          facts[`${name}/${scale}/${id}`] = Math.hypot(a![0] - b![0], a![1] - b![1]);
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "road-wheels": {
    subject: () => {
      const facts: Facts = {};
      for (const [name,f] of Object.entries(vectors.roadWheels)) {
        const asset = catalogAsset(name), high = fineOf(asset);
        for (const [scale,v] of Object.entries(asset.volumes ?? {})) {
          if (v.status !== "authored") throw new Error(name);
          for (const corner of ["fl","fr","rl","rr"]) {
            const at = `${name}/${scale}/${corner}`;
            const id = (part:string) => f.style==="spoked"?part+"-"+corner:corner+"-"+part;
            const kept = (part:string) => admits(high.body.find(q=>q.id===id(part)), scale);
            const tyre = v.body.find(q=>q.id===id("tyre"));
            if (tyre?.kind!=="revolve") throw new Error(name+" "+corner+" 1:"+scale);
            expect(Math.max(...tyre.profile.map(p=>p[1]))*2).toBeCloseTo(f.diameterM,4);
            expect(Math.min(...tyre.profile.map(p=>p[1]))).toBeGreaterThan(.16);
            expect(v.thermal.some(s=>"of" in s && s.of===tyre.id && s.region==="tyres")).toBe(true);
            facts[`${at}/tyreDiameter`] = Math.max(...tyre.profile.map(p=>p[1]))*2;
            facts[`${at}/tyreOpenBead`] = Math.min(...tyre.profile.map(p=>p[1]))>.16;
            facts[`${at}/tyreThermal`] = v.thermal.some(s=>"of" in s && s.of===tyre.id && s.region==="tyres");
            const metal = ["rim","hub"].filter(kept).map(id);
            if (kept("rim")) {
              const rim = v.body.find(q=>q.id===id("rim"));
              if (rim?.kind!=="revolve") throw new Error(name+" "+corner+" 1:"+scale);
              expect(new Vector3(...tyre.origin!).distanceTo(new Vector3(...rim.origin!))).toBeLessThan(.00001);
              facts[`${at}/rimCoaxial`] = new Vector3(...tyre.origin!).distanceTo(new Vector3(...rim.origin!)) < .00001;
            }
            const web = f.style==="spoked"?"spokes":f.style==="cast"?"spoke":"disc-wheel";
            if (!kept(web)) {
              for (const part of metal) {
                expect(v.structure.some(s=>"of" in s && s.of===part), part+" 1:"+scale).toBe(true);
                expect(v.thermal.some(s=>"of" in s && s.of===part && s.region==="wheel-metal"), part+" 1:"+scale).toBe(true);
                facts[`${at}/carried/${part}`] = [v.structure.some(s=>"of" in s && s.of===part), v.thermal.some(s=>"of" in s && s.of===part && s.region==="wheel-metal")];
              }
              continue;
            }
            const centre = v.body.find(q=>q.id===id(web));
            if (!centre) throw new Error("Missing wheel centre "+name+" "+corner+" 1:"+scale);
            if (f.style==="pressed") {
              if (centre.kind!=="polyhedron") throw new Error("Missing pressed web");
              const vertices = centre.vertices.map(p=>new Vector3(...p));
              const hits = (r:number,angle:number) => {
                const ray = new Ray(new Vector3(r*Math.cos(angle),r*Math.sin(angle),-2),new Vector3(0,0,1));
                return centre.triangles.some(([a,b,c])=>ray.intersectTriangle(vertices[a]!,vertices[b]!,vertices[c]!,false,new Vector3())!==null);
              };
              for (let i=0;i<f.slots;i++) {
                expect(hits(.124,2*Math.PI*i/f.slots)).toBe(false);
                expect(hits(.124,2*Math.PI*(i+.5)/f.slots)).toBe(true);
                facts[`${at}/slot/${i}`] = [hits(.124,2*Math.PI*i/f.slots), hits(.124,2*Math.PI*(i+.5)/f.slots)];
              }
            } else {
              expect(centre.repeat?.count).toBe(f.slots);
              facts[`${at}/repeat`] = centre.repeat?.count;
            }
            for (const part of [centre.id,...metal]) {
              expect(v.structure.some(s=>"of" in s && s.of===part), part+" 1:"+scale).toBe(true);
              expect(v.thermal.some(s=>"of" in s && s.of===part && s.region==="wheel-metal"), part+" 1:"+scale).toBe(true);
              facts[`${at}/carried/${part}`] = [v.structure.some(s=>"of" in s && s.of===part), v.thermal.some(s=>"of" in s && s.of===part && s.region==="wheel-metal")];
            }
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const facts: Facts = {};
      for (const [name, f] of Object.entries(vectors.roadWheels)) {
        const asset = raw(name), high = asset.volumes["50"];
        for (const [scale, v] of scalesOf(asset)) for (const corner of ["fl", "fr", "rl", "rr"]) {
          const at = `${name}/${scale}/${corner}`;
          const id = (part: string) => (f.style === "spoked" ? `${part}-${corner}` : `${corner}-${part}`);
          const kept = (part: string) => admits(high.body.find((q: Raw) => q.id === id(part)), scale);
          const tyre = v.body.find((q: Raw) => q.id === id("tyre"));
          const radii: number[] = tyre.profile.map((p: number[]) => p[1]);
          facts[`${at}/tyreDiameter`] = 2 * Math.max(...radii);
          facts[`${at}/tyreOpenBead`] = Math.min(...radii) > 0.16;
          facts[`${at}/tyreThermal`] = tracesOf(v.thermal, tyre.id, "tyres");
          const metal = ["rim", "hub"].filter(kept).map(id);
          if (kept("rim")) {
            const rim = v.body.find((q: Raw) => q.id === id("rim"));
            facts[`${at}/rimCoaxial`] = Math.hypot(tyre.origin[0] - rim.origin[0], tyre.origin[1] - rim.origin[1], tyre.origin[2] - rim.origin[2]) < 0.00001;
          }
          const web = f.style === "spoked" ? "spokes" : f.style === "cast" ? "spoke" : "disc-wheel";
          const carried = (part: string) => [tracesOf(v.structure, part), tracesOf(v.thermal, part, "wheel-metal")];
          if (!kept(web)) {
            for (const part of metal) facts[`${at}/carried/${part}`] = carried(part);
            continue;
          }
          const centre = v.body.find((q: Raw) => q.id === id(web));
          if (f.style === "pressed") {
            for (let i = 0; i < f.slots; i++) {
              const probe = (turn: number) => crosses(centre, new Vector3(0.124 * Math.cos(2 * Math.PI * turn / f.slots), 0.124 * Math.sin(2 * Math.PI * turn / f.slots), -2), new Vector3(0, 0, 1));
              facts[`${at}/slot/${i}`] = [probe(i), probe(i + 0.5)];
            }
          } else facts[`${at}/repeat`] = centre.repeat?.count;
          for (const part of [centre.id, ...metal]) facts[`${at}/carried/${part}`] = carried(part);
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "squirrel-brush": {
    subject: () => {
      const f = vectors.squirrelBrush, asset = catalogAsset(f.asset), high = fineOf(asset);
      const bones = asset.rig.bones.filter(b => /^tail-\d+$/.test(b.id));
      expect(bones).toHaveLength(f.segments);
      expect(bones.reduce((sum,b) => sum+b.lengthM,0)).toBeCloseTo(f.lengthM,6);
      expect(bones.reduce((sum,b) => sum+b.mass!.kg,0)).toBeCloseTo(f.massKg,6);
      const facts: Facts = { segments: bones.length, lengthM: bones.reduce((sum,b) => sum+b.lengthM,0), massKg: bones.reduce((sum,b) => sum+b.mass!.kg,0) };
      const v = (point: {x:number;y:number;z:number}) => new Vector3(point.x,point.y,point.z);
      for (const pose of asset.poses) {
        const state = evaluate(asset,{kind:"pose",pose:pose.id});
        for (const [i,bone] of bones.slice(0,-1).entries()) {
          const parent = state.bones[bone.id]!.frame, next = bones[i+1]!;
          expect(next.parent).toBe(bone.id);
          const gap = v(parent.o).addScaledVector(v(parent.u),bone.lengthM).distanceTo(v(state.bones[next.id]!.frame.o));
          expect(gap).toBeLessThan(.00001);
          facts[`${pose.id}/${bone.id}/chained`] = [next.parent, gap < .00001];
        }
      }
      for (const [i,scale] of (["50","100","200","500"] as const).entries()) {
        const vol = asset.volumes?.[scale];
        if (vol?.status !== "authored") throw new Error(scale);
        const locks = vol.body.filter(s => s.id.startsWith("brush-lock-"));
        expect(locks).toHaveLength(f.guardLocks[i]!);
        facts[`${scale}/locks`] = locks.length;
        for (const lock of locks) {
          expect(vol.thermal.some(s => "of" in s && s.of === lock.id && s.region === "tail-fur")).toBe(true);
          facts[`${scale}/lock/${lock.id}`] = vol.thermal.some(s => "of" in s && s.of === lock.id && s.region === "tail-fur");
        }
        for (const [j,bone] of bones.entries()) {
          const centra = (list: typeof vol.structure) => list.filter(s => s.member === bone.id && s.id.startsWith("caudal-centrum-"));
          if (centra(high.structure).every(s => admits(s, scale, true))) {
            expect(centra(vol.structure), scale+" "+bone.id).toHaveLength(f.centra[j]!);
            facts[`${scale}/${bone.id}/centra`] = centra(vol.structure).length;
          }
          expect(carried(vol.structure, bone.id), scale+" "+bone.id).toBe(true);
          facts[`${scale}/${bone.id}/carried`] = carried(vol.structure, bone.id);
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.squirrelBrush, asset = raw(f.asset), high = asset.volumes["50"];
      const bones = asset.rig.bones.filter((b: Raw) => /^tail-\d+$/.test(b.id));
      const facts: Facts = { segments: bones.length, lengthM: bones.reduce((sum: number, b: Raw) => sum + b.lengthM, 0), massKg: bones.reduce((sum: number, b: Raw) => sum + b.mass.kg, 0) };
      for (const pose of asset.poses) {
        const state = evaluate(asset, { kind: "pose", pose: pose.id });
        for (let i = 0; i + 1 < bones.length; i++) {
          const here = state.bones[bones[i].id]!.frame, next = state.bones[bones[i + 1].id]!.frame;
          const tip = [here.o.x + here.u.x * bones[i].lengthM, here.o.y + here.u.y * bones[i].lengthM, here.o.z + here.u.z * bones[i].lengthM];
          facts[`${pose.id}/${bones[i].id}/chained`] = [bones[i + 1].parent, Math.hypot(tip[0]! - next.o.x, tip[1]! - next.o.y, tip[2]! - next.o.z) < 0.00001];
        }
      }
      for (const scale of ["50", "100", "200", "500"]) {
        const vol = asset.volumes[scale];
        const locks = vol.body.filter((s: Raw) => s.id.startsWith("brush-lock-"));
        facts[`${scale}/locks`] = locks.length;
        for (const lock of locks) facts[`${scale}/lock/${lock.id}`] = tracesOf(vol.thermal, lock.id, "tail-fur");
        for (const bone of bones) {
          const centra = (list: Raw[]) => list.filter((s) => s.member === bone.id && s.id.startsWith("caudal-centrum-"));
          if (centra(high.structure).every((s) => admits(s, scale, true))) facts[`${scale}/${bone.id}/centra`] = centra(vol.structure).length;
          facts[`${scale}/${bone.id}/carried`] = carried(vol.structure, bone.id);
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "cycle-spokes": {
    subject: () => {
      const facts: Facts = {};
      for (const [name, spec] of Object.entries(vectors.cycleWheels)) {
        for (const [scale, volume] of Object.entries(catalogAsset(name).volumes)) {
          if (volume.status !== "authored") throw new Error("Missing bicycle");
          for (const end of ["f", "r"]) {
            const at = `${name}/${scale}/${end}`;
            const wheel = volume.body.filter(s => s.bone === "wheel-" + end);
            const spokes = wheel.filter(s => s.id.startsWith("spoke-"));
            expect(spokes.reduce((n, s) => n + (s.repeat?.count ?? 1), 0)).toBe(spec.spokes);
            facts[`${at}/spokes`] = spokes.reduce((n, s) => n + (s.repeat?.count ?? 1), 0);
            for (const spoke of spokes) {
              const nipple = wheel.find(s => s.id === spoke.id.replace("spoke-", "nipple-"));
              if (nipple?.kind !== "polyhedron") throw new Error("Missing nipple");
              const vertices = nipple.vertices.map(p => new Vector3(...p));
              const center = (points: Vector3[]) => points.reduce((sum, p) => sum.add(p), new Vector3()).divideScalar(points.length);
              const start = center(vertices.slice(0,8)), stop = center(vertices.slice(-8));
              const axis = stop.clone().sub(start).normalize();
              const ray = new Ray(start.clone().addScaledVector(axis,-.01),axis);
              expect(start.distanceTo(stop)).toBeCloseTo(spec.nippleM,5);
              const blocked = nipple.triangles.some(([i,j,k]) => ray.intersectTriangle(vertices[i]!,vertices[j]!,vertices[k]!,false,new Vector3()));
              expect(blocked).toBe(false);
              facts[`${at}/${spoke.id}`] = [start.distanceTo(stop), !!blocked];
            }
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const facts: Facts = {};
      for (const name of Object.keys(vectors.cycleWheels)) {
        for (const [scale, volume] of scalesOf(raw(name))) for (const end of ["f", "r"]) {
          const at = `${name}/${scale}/${end}`;
          const wheel = volume.body.filter((s: Raw) => s.bone === "wheel-" + end);
          const spokes = wheel.filter((s: Raw) => s.id.startsWith("spoke-"));
          facts[`${at}/spokes`] = spokes.map((s: Raw) => s.repeat?.count ?? 1).reduce((n: number, c: number) => n + c, 0);
          for (const spoke of spokes) {
            const nipple = wheel.find((s: Raw) => s.id === spoke.id.replace("spoke-", "nipple-"));
            const mean = (rows: number[][]) => new Vector3(...[0, 1, 2].map((k) => rows.reduce((sum, row) => sum + row[k]!, 0) / rows.length) as [number, number, number]);
            const start = mean(nipple.vertices.slice(0, 8)), stop = mean(nipple.vertices.slice(-8));
            const axis = new Vector3().subVectors(stop, start).normalize();
            facts[`${at}/${spoke.id}`] = [start.distanceTo(stop), crosses(nipple, start.clone().addScaledVector(axis, -0.01), axis)];
          }
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "scooter-cartridges": {
    subject: () => {
      const f = vectors.scooterCartridges, asset = catalogAsset(f.asset), high = fineOf(asset);
      const facts: Facts = {};
      for (const [scale, volume] of Object.entries(asset.volumes ?? {})) {
        if (volume.status !== "authored") throw new Error("Missing scooter");
        expect(volume.body.some(s => s.bone === "wheel-r"), scale).toBe(true);
        facts[`${scale}/wheel`] = volume.body.some(s => s.bone === "wheel-r");
        const rim = volume.body.find(s => s.id === "web-r");
        if (admits(high.body.find(s => s.id === "web-r"), scale)) {
          expect(rim?.kind === "extrude" && rim.holes?.length, scale).toBe(f.windows);
          facts[`${scale}/windows`] = rim?.kind === "extrude" ? rim.holes?.length : null;
        }
        if (!high.body.filter(s => s.id.startsWith("bearing-r-")).every(s => admits(s, scale))) continue;
        const bearings = volume.body.filter(s => s.id.startsWith("bearing-r-"));
        expect(bearings, scale).toHaveLength(2);
        facts[`${scale}/bearings`] = bearings.length;
        for (const bearing of bearings) {
          if (bearing.kind !== "revolve") throw new Error("Missing annular bearing");
          const radii = bearing.profile.map(p => p[1]);
          expect(2 * Math.min(...radii)).toBeCloseTo(f.boreM,7);
          expect(2 * Math.max(...radii)).toBeCloseTo(f.outsideM,7);
          expect(Math.max(...bearing.profile.map(p => p[0]))).toBeCloseTo(f.widthM,7);
          facts[`${scale}/${bearing.id}`] = [2 * Math.min(...radii), 2 * Math.max(...radii), Math.max(...bearing.profile.map(p => p[0]))];
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.scooterCartridges, asset = raw(f.asset), high = asset.volumes["50"];
      const facts: Facts = {};
      for (const [scale, volume] of scalesOf(asset)) {
        facts[`${scale}/wheel`] = volume.body.some((s: Raw) => s.bone === "wheel-r");
        if (admits(high.body.find((s: Raw) => s.id === "web-r"), scale)) {
          const rim = volume.body.find((s: Raw) => s.id === "web-r");
          facts[`${scale}/windows`] = rim?.kind === "extrude" ? rim.holes?.length : null;
        }
        if (!high.body.filter((s: Raw) => s.id.startsWith("bearing-r-")).every((s: Raw) => admits(s, scale))) continue;
        const bearings = volume.body.filter((s: Raw) => s.id.startsWith("bearing-r-"));
        facts[`${scale}/bearings`] = bearings.length;
        for (const bearing of bearings) {
          const radial: number[] = bearing.profile.map((p: number[]) => p[1]);
          facts[`${scale}/${bearing.id}`] = [2 * Math.min(...radial), 2 * Math.max(...radial), Math.max(...bearing.profile.map((p: number[]) => p[0]))];
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "scissor-bearings": {
    subject: () => {
      const f = vectors.scissorBearings, asset = catalogAsset(f.asset), high = fineOf(asset);
      const facts: Facts = {};
      for (const [scale, volume] of Object.entries(asset.volumes ?? {})) {
        if (volume.status !== "authored") throw new Error("Missing scissor volume");
        for (const side of ["a","b"]) for (const index of [1,2,3,4]) {
          expect(volume.body.some(s => s.bone === side+index), scale+" "+side+index).toBe(true);
          facts[`${scale}/${side}${index}/body`] = volume.body.some(s => s.bone === side+index);
          if (!admits(high.body.find(s => s.id === `arm-${side}${index}`), scale)) continue;
          const arm = volume.body.find(s => s.id === `arm-${side}${index}`);
          if (arm?.kind !== "polyhedron") throw new Error("Missing bored link");
          const vertices = arm.vertices.map(p => new Vector3(...p));
          for (const [station, x] of f.stationsM.entries()) {
            const rayHits = (y: number) => {
              const ray = new Ray(new Vector3(x,y,-1), new Vector3(0,0,1));
              return arm.triangles.some(([i,j,k]) => ray.intersectTriangle(vertices[i]!,vertices[j]!,vertices[k]!,false,new Vector3()) !== null);
            };
            expect(rayHits(f.boreRadiusM)).toBe(false);
            expect(rayHits(f.sleeveRadiusM + 0.0025)).toBe(true);
            facts[`${scale}/${side}${index}/${station}/rays`] = [rayHits(f.boreRadiusM), rayHits(f.sleeveRadiusM + 0.0025)];
            if (!admits(high.body.find(s => s.id === `sleeve-${side}${index}-${station}`), scale)) continue;
            const sleeve = volume.body.find(s => s.id === `sleeve-${side}${index}-${station}`);
            if (sleeve?.kind !== "revolve") throw new Error("Missing sleeve");
            expect(Math.min(...sleeve.profile.map(p => p[1]))).toBeCloseTo(f.boreRadiusM,6);
            expect(f.boreRadiusM).toBeGreaterThan(f.pinRadiusM);
            facts[`${scale}/${side}${index}/${station}/sleeve`] = [Math.min(...sleeve.profile.map(p => p[1])), f.boreRadiusM > f.pinRadiusM];
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.scissorBearings, asset = raw(f.asset), high = asset.volumes["50"];
      const facts: Facts = {};
      for (const [scale, volume] of scalesOf(asset)) for (const side of ["a", "b"]) for (const index of [1, 2, 3, 4]) {
        facts[`${scale}/${side}${index}/body`] = volume.body.some((s: Raw) => s.bone === side + index);
        if (!admits(high.body.find((s: Raw) => s.id === `arm-${side}${index}`), scale)) continue;
        const arm = volume.body.find((s: Raw) => s.id === `arm-${side}${index}`);
        for (const [station, x] of (f.stationsM as number[]).entries()) {
          const probe = (y: number) => crosses(arm, new Vector3(x, y, -1), new Vector3(0, 0, 1));
          facts[`${scale}/${side}${index}/${station}/rays`] = [probe(f.boreRadiusM), probe(f.sleeveRadiusM + 0.0025)];
          if (!admits(high.body.find((s: Raw) => s.id === `sleeve-${side}${index}-${station}`), scale)) continue;
          const sleeve = volume.body.find((s: Raw) => s.id === `sleeve-${side}${index}-${station}`);
          facts[`${scale}/${side}${index}/${station}/sleeve`] = [Math.min(...sleeve.profile.map((p: number[]) => p[1])), f.boreRadiusM > f.pinRadiusM];
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "crawler-rollers": {
    subject: () => {
      const f = vectors.crawler, asset = catalogAsset(f.asset), high = fineOf(asset);
      const kept = (scale: string, prefix: string) => high.body.filter(s => s.id.startsWith(prefix)).every(s => admits(s, scale));
      const facts: Facts = {};
      for (const [scale, volume] of Object.entries(asset.volumes ?? {})) {
        if (volume.status !== "authored") throw new Error("Missing crawler volume");
        const cheeks = volume.body.filter(s => s.id.startsWith("idler-yoke-"));
        expect(cheeks, scale).toHaveLength(2);
        facts[`${scale}/cheeks`] = cheeks.length;
        if (kept(scale, "idler-cross-pin")) {
          const pin = volume.body.find(s => s.id === "idler-cross-pin");
          if (pin?.kind !== "revolve") throw new Error("Missing idler cross pin 1:"+scale);
          if (kept(scale, "idler-yoke-")) for (const cheek of cheeks) {
            if (cheek.kind !== "extrude" || !cheek.holes?.[0]) throw new Error("Missing yoke bore 1:"+scale);
            for (const [x,y] of cheek.holes[0]) expect(Math.hypot(x-pin.origin[0],y-pin.origin[1])-pin.profile[0]![1], scale).toBeCloseTo(f.idlerClearanceM,4);
            facts[`${scale}/${cheek.id}/clearance`] = cheek.holes[0].map(([x,y]) => Math.hypot(x-pin.origin[0],y-pin.origin[1])-pin.profile[0]![1]);
          }
        }
        for (const side of ["l","r"]) {
          if (!kept(scale, "roller-"+side)) continue;
          const roller = volume.body.find(s => s.id === "roller-"+side);
          expect(roller?.repeat?.count, scale).toBe(f.rollersPerSide);
          expect(volume.structure.some(s => "of" in s && s.of === roller?.id)).toBe(true);
          facts[`${scale}/roller-${side}`] = [roller?.repeat?.count, volume.structure.some(s => "of" in s && s.of === roller?.id)];
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.crawler, asset = raw(f.asset), high = asset.volumes["50"];
      const kept = (scale: string, prefix: string) => high.body.filter((s: Raw) => s.id.startsWith(prefix)).every((s: Raw) => admits(s, scale));
      const facts: Facts = {};
      for (const [scale, volume] of scalesOf(asset)) {
        const cheeks = volume.body.filter((s: Raw) => s.id.startsWith("idler-yoke-"));
        facts[`${scale}/cheeks`] = cheeks.length;
        if (kept(scale, "idler-cross-pin")) {
          const pin = volume.body.find((s: Raw) => s.id === "idler-cross-pin");
          if (kept(scale, "idler-yoke-")) for (const cheek of cheeks) facts[`${scale}/${cheek.id}/clearance`] = cheek.holes[0].map(([x, y]: number[]) => Math.hypot(x! - pin.origin[0], y! - pin.origin[1]) - pin.profile[0][1]);
        }
        for (const side of ["l", "r"]) {
          if (!kept(scale, "roller-" + side)) continue;
          const roller = volume.body.find((s: Raw) => s.id === "roller-" + side);
          facts[`${scale}/roller-${side}`] = [roller?.repeat?.count, tracesOf(volume.structure, roller?.id)];
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "industrial-tyres": {
    subject: () => {
      const facts: Facts = {};
      for (const [name,count] of Object.entries(vectors.industrialTyres)) for (const [scale, volume] of Object.entries(catalogAsset(name).volumes)) {
        if (volume.status !== "authored") throw new Error("Missing wheel volume");
        const tyres = volume.body.filter(s => s.id.startsWith("tyre-") && s.bone.startsWith("wheel-"));
        expect(tyres).toHaveLength(count);
        facts[`${name}/${scale}/tyres`] = tyres.length;
        for (const tyre of tyres) {
          expect(volume.structure.some(s => "of" in s && s.of === tyre.id)).toBe(true);
          expect(volume.thermal.some(s => "of" in s && s.of === tyre.id && s.region === "tyres")).toBe(true);
          facts[`${name}/${scale}/${tyre.id}`] = [volume.structure.some(s => "of" in s && s.of === tyre.id), volume.thermal.some(s => "of" in s && s.of === tyre.id && s.region === "tyres")];
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const facts: Facts = {};
      for (const name of Object.keys(vectors.industrialTyres)) for (const [scale, volume] of scalesOf(raw(name))) {
        const tyres = volume.body.filter((s: Raw) => s.id.startsWith("tyre-") && s.bone.startsWith("wheel-"));
        facts[`${name}/${scale}/tyres`] = tyres.length;
        for (const tyre of tyres) facts[`${name}/${scale}/${tyre.id}`] = [tracesOf(volume.structure, tyre.id), tracesOf(volume.thermal, tyre.id, "tyres")];
      }
      return { projection: sorted(facts) };
    },
  },
};


const catalog2 = {
  "crane-trolley": {
    subject: () => {
      const f = vectors.craneCarriage, asset = catalogAsset(f.asset), high = fineOf(asset);
      const joint = asset.rig.bones.find(b => b.id === "trolley")!;
      const facts: Facts = {};
      for (const [scale, vol] of Object.entries(asset.volumes ?? {})) {
        if (vol.status !== "authored") throw new Error(asset.id);
        for (const side of ["r","l"]) {
          const rail = vol.body.find(s => s.id === "jib-rail-"+side);
          if (rail?.kind !== "box") throw new Error("Missing jib rail");
          const railTop = rail.transform!.translation![1]+rail.size[1]/2;
          expect(vol.body.some(s => s.bone === "trolley"), scale).toBe(true);
          facts[`${scale}/${side}/trolley`] = vol.body.some(s => s.bone === "trolley");
          if (![1,2].every(i => admits(high.body.find(s => s.id === "trolley-wheel-"+side+"-"+i), scale))) continue;
          const points = [1,2].map(i => {
            const wheel = vol.body.find(s => s.id === "trolley-wheel-"+side+"-"+i);
            if (wheel?.kind !== "revolve") throw new Error("Missing trolley wheel");
            const origin = new Vector3(...wheel.origin);
            expect(origin.y+joint.y-f.treadRadiusM).toBeCloseTo(railTop,4);
            expect(Math.max(...wheel.profile.map(p => p[1]))).toBeCloseTo(f.flangeRadiusM,4);
            expect(vol.structure.some(q => "of" in q && q.of === wheel.id && q.part === "joint")).toBe(true);
            expect(vol.thermal.some(q => "of" in q && q.of === wheel.id && q.region === "trolley")).toBe(true);
            facts[`${scale}/${side}/${i}`] = { treadToRail: origin.y+joint.y-f.treadRadiusM-railTop, flange: Math.max(...wheel.profile.map(p => p[1])), joint: vol.structure.some(q => "of" in q && q.of === wheel.id && q.part === "joint"), thermal: vol.thermal.some(q => "of" in q && q.of === wheel.id && q.region === "trolley") };
            return origin;
          });
          expect(points[0]!.distanceTo(points[1]!)).toBeCloseTo(f.wheelbaseM,4);
          facts[`${scale}/${side}/wheelbase`] = points[0]!.distanceTo(points[1]!);
        }
        for (const i of [1,2]) {
          if (!admits(high.body.find(s => s.id === "trolley-sheave-"+i), scale)) continue;
          const sheave = vol.body.find(s => s.id === "trolley-sheave-"+i);
          if (sheave?.kind !== "revolve") throw new Error("Missing trolley sheave");
          const centre = sheave.profile.find(p => Math.abs(p[0]-.03)<1e-5)!;
          expect(Math.max(...sheave.profile.map(p => p[1]))-centre[1]).toBeCloseTo(f.grooveDepthM,4);
          facts[`${scale}/sheave/${i}`] = Math.max(...sheave.profile.map(p => p[1]))-centre[1];
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.craneCarriage, asset = raw(f.asset), high = asset.volumes["50"];
      const joint = asset.rig.bones.find((b: Raw) => b.id === "trolley");
      const facts: Facts = {};
      for (const [scale, vol] of scalesOf(asset)) {
        for (const side of ["r", "l"]) {
          const rail = vol.body.find((s: Raw) => s.id === "jib-rail-" + side);
          const railTop = rail.transform.translation[1] + rail.size[1] / 2;
          facts[`${scale}/${side}/trolley`] = vol.body.some((s: Raw) => s.bone === "trolley");
          if (![1, 2].every((i) => admits(high.body.find((s: Raw) => s.id === `trolley-wheel-${side}-${i}`), scale))) continue;
          const origins = [1, 2].map((i) => {
            const wheel = vol.body.find((s: Raw) => s.id === `trolley-wheel-${side}-${i}`);
            const radii: number[] = wheel.profile.map((p: number[]) => p[1]);
            facts[`${scale}/${side}/${i}`] = { treadToRail: wheel.origin[1] + joint.y - f.treadRadiusM - railTop, flange: Math.max(...radii), joint: vol.structure.some((q: Raw) => q.of === wheel.id && q.part === "joint"), thermal: tracesOf(vol.thermal, wheel.id, "trolley") };
            return wheel.origin as number[];
          });
          facts[`${scale}/${side}/wheelbase`] = Math.hypot(origins[0]![0]! - origins[1]![0]!, origins[0]![1]! - origins[1]![1]!, origins[0]![2]! - origins[1]![2]!);
        }
        for (const i of [1, 2]) {
          if (!admits(high.body.find((s: Raw) => s.id === "trolley-sheave-" + i), scale)) continue;
          const sheave = vol.body.find((s: Raw) => s.id === "trolley-sheave-" + i);
          const groove = sheave.profile.find((p: number[]) => Math.abs(p[0]! - 0.03) < 1e-5);
          facts[`${scale}/sheave/${i}`] = Math.max(...sheave.profile.map((p: number[]) => p[1])) - groove[1];
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "skateboard-wheels": {
    subject: () => {
      const f = vectors.skateboard, asset = catalogAsset(f.asset), high = fineOf(asset);
      const facts: Facts = {};
      for (const [scale, vol] of Object.entries(asset.volumes ?? {})) {
        if (vol.status !== "authored") throw new Error(asset.id);
        expect(vol.thermal.some(s => s.region === "deck"), scale).toBe(true);
        expect(vol.thermal.some(s => s.region === "wheels"), scale).toBe(true);
        facts[`${scale}/surfaces`] = [vol.thermal.some(s => s.region === "deck"), vol.thermal.some(s => s.region === "wheels")];
        for (const side of ["l","r"]) {
          if (!admits(high.body.find(s => s.id === "deck-"+side), scale)) continue;
          const deck = vol.body.find(s => s.id === "deck-"+side);
          if (deck?.kind !== "loft") throw new Error("Missing concave deck half");
          for (const section of deck.sections) expect(section.ry*2).toBeCloseTo(f.deckGaugeM,5);
          facts[`${scale}/deck-${side}`] = deck.sections.map(section => section.ry*2);
        }
        for (const end of ["f","r"]) {
          if (!["l","r"].every(side => admits(high.body.find(q => q.id === "wheel-"+end+"-"+side), scale))) continue;
          const centres = ["l","r"].map(side => {
            const wheel = vol.body.find(q => q.id === "wheel-"+end+"-"+side);
            if (wheel?.kind !== "revolve") throw new Error("Missing road wheel");
            expect(wheel.bone).toBe("wheel-"+end);
            expect(Math.max(...wheel.profile.map(p => p[1]))).toBeCloseTo(f.wheelRadiusM,5);
            expect(vol.thermal.some(s => "of" in s && s.of === wheel.id && s.region === "wheels")).toBe(true);
            expect(vol.structure.some(s => "of" in s && s.of === wheel.id && s.member === wheel.bone)).toBe(true);
            facts[`${scale}/wheel-${end}-${side}`] = { bone: wheel.bone, radius: Math.max(...wheel.profile.map(p => p[1])), thermal: vol.thermal.some(s => "of" in s && s.of === wheel.id && s.region === "wheels"), structure: vol.structure.some(s => "of" in s && s.of === wheel.id && s.member === wheel.bone) };
            return new Vector3(...wheel.origin);
          });
          expect(centres[0]!.distanceTo(centres[1]!)).toBeCloseTo(f.trackM,4);
          facts[`${scale}/track-${end}`] = centres[0]!.distanceTo(centres[1]!);
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.skateboard, asset = raw(f.asset), high = asset.volumes["50"];
      const facts: Facts = {};
      for (const [scale, vol] of scalesOf(asset)) {
        facts[`${scale}/surfaces`] = [vol.thermal.some((s: Raw) => s.region === "deck"), vol.thermal.some((s: Raw) => s.region === "wheels")];
        for (const side of ["l", "r"]) {
          if (!admits(high.body.find((s: Raw) => s.id === "deck-" + side), scale)) continue;
          facts[`${scale}/deck-${side}`] = vol.body.find((s: Raw) => s.id === "deck-" + side).sections.map((section: Raw) => section.ry * 2);
        }
        for (const end of ["f", "r"]) {
          if (!["l", "r"].every((side) => admits(high.body.find((q: Raw) => q.id === `wheel-${end}-${side}`), scale))) continue;
          const origins = ["l", "r"].map((side) => {
            const wheel = vol.body.find((q: Raw) => q.id === `wheel-${end}-${side}`);
            facts[`${scale}/wheel-${end}-${side}`] = { bone: wheel.bone, radius: Math.max(...wheel.profile.map((p: number[]) => p[1])), thermal: tracesOf(vol.thermal, wheel.id, "wheels"), structure: vol.structure.some((s: Raw) => s.of === wheel.id && s.member === wheel.bone) };
            return wheel.origin as number[];
          });
          facts[`${scale}/track-${end}`] = Math.hypot(origins[0]![0]! - origins[1]![0]!, origins[0]![1]! - origins[1]![1]!, origins[0]![2]! - origins[1]![2]!);
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "canine-lumbar": {
    subject: () => {
      const f = vectors.canineLumbar, asset = catalogAsset(f.asset), high = fineOf(asset);
      const levels = Array.from({length:f.levels}, (_,i) => high.structure.find(s => s.id === "lumbar-l"+(i+1)));
      const facts: Facts = {};
      for (const [scale, vol] of Object.entries(asset.volumes ?? {})) {
        if (vol.status !== "authored") throw new Error(asset.id);
        expect(carried(vol.structure, "lumbar"), scale).toBe(true);
        facts[`${scale}/carried`] = carried(vol.structure, "lumbar");
        if (!levels.every(level => admits(level, scale, true))) continue;
        let previous = Infinity;
        for (let level=1; level<=f.levels; level++) {
          const body = vol.structure.find(s => s.id === "lumbar-l"+level);
          if (!body || !("kind" in body) || body.kind !== "polyhedron") throw new Error("Missing lumbar vertebra L"+level);
          expect(body.bone).toBe("lumbar");
          const points = body.vertices.map(p => new Vector3(...p));
          const center = points.reduce((x,p) => x+p.x,0)/points.length;
          expect(center).toBeLessThan(previous);
          const ordered = center < previous;
          previous = center;
          const hits = (y:number) => {
            const ray = new Ray(new Vector3(-1,y,0),new Vector3(1,0,0)), point = new Vector3();
            return body.triangles.some(([a,b,c]) => ray.intersectTriangle(points[a]!,points[b]!,points[c]!,false,point) !== null);
          };
          expect(hits(f.canalHeightM)).toBe(false);
          expect(hits(f.centrumHeightM)).toBe(true);
          facts[`${scale}/l${level}`] = { bone: body.bone, ordered, canal: hits(f.canalHeightM), centrum: hits(f.centrumHeightM) };
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.canineLumbar, asset = raw(f.asset), high = asset.volumes["50"];
      const levels = Array.from({ length: f.levels }, (_, i) => high.structure.find((s: Raw) => s.id === "lumbar-l" + (i + 1)));
      const facts: Facts = {};
      for (const [scale, vol] of scalesOf(asset)) {
        facts[`${scale}/carried`] = carried(vol.structure, "lumbar");
        if (!levels.every((level) => admits(level, scale, true))) continue;
        let previous = Infinity;
        for (let level = 1; level <= f.levels; level++) {
          const body = vol.structure.find((s: Raw) => s.id === "lumbar-l" + level);
          const centre = (body.vertices as number[][]).reduce((sum, p) => sum + p[0]!, 0) / body.vertices.length;
          facts[`${scale}/l${level}`] = { bone: body.bone, ordered: centre < previous, canal: crosses(body, new Vector3(-1, f.canalHeightM, 0), new Vector3(1, 0, 0)), centrum: crosses(body, new Vector3(-1, f.centrumHeightM, 0), new Vector3(1, 0, 0)) };
          previous = centre;
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "breathing-doe": {
    subject: () => {
      const f = vectors.goatBarrel, asset = catalogAsset(f.asset);
      const facts: Facts = {};
      for (const pose of asset.poses) {
        const samples = f.timesS.map(timeS => {
          const state = evaluate(asset, { kind: "pose", pose: pose.id, timeS });
          return { frameOf: posedFrames(asset, state.bones), pelvis: state.bones.pelvis!.frame.o };
        });
        for (const [scale, vol] of Object.entries(asset.volumes ?? {})) {
          if (vol.status !== "authored") throw new Error(scale);
          const junctions = samples.map(({ frameOf, pelvis }) => {
            const ends = f.parts.map(id => {
              const segment = vol.body.find(q => q.id === id);
              if (segment?.kind !== "loft") throw new Error(id);
              const { o, u, v, w } = frameOf(segment);
              const world = (ring: readonly (readonly number[])[]) => ring.map(([x, y, z]) => new Vector3(
                o.x - pelvis.x + u.x*x! + v.x*y! + w.x*z!,
                o.y - pelvis.y + u.y*x! + v.y*y! + w.y*z!,
                o.z - pelvis.z + u.z*x! + v.z*y! + w.z*z!,
              ));
              const rings = loftRings(segment);
              return { first: world(rings[0]!), last: world(rings.at(-1)!) };
            });
            return ends.slice(1).map((next, i) => {
              const gap = Math.max(...next.first.map((point, k) => point.distanceTo(ends[i]!.last[k]!)));
              expect(gap, `${pose.id} 1:${scale} ${f.parts[i]}`).toBeLessThan(f.jointToleranceM);
              return next.first[0]!;
            });
          });
          const travel = [...junctions[0]!.entries()].map(([i, start]) => Math.max(...junctions.map(sample => start.distanceTo(sample[i]!))));
          for (const value of travel) expect(value).toBeGreaterThan(f.minimumTravelM);
          facts[`${pose.id}/${scale}`] = { coincident: true, moves: travel.map(value => value > f.minimumTravelM) };
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.goatBarrel, asset = raw(f.asset);
      const facts: Facts = {};
      for (const pose of asset.poses) {
        const samples = f.timesS.map((timeS) => {
          const state = evaluate(asset, { kind: "pose", pose: pose.id, timeS });
          return { frameOf: posedFrames(asset, state.bones), pelvis: new Vector3(state.bones.pelvis!.frame.o.x, state.bones.pelvis!.frame.o.y, state.bones.pelvis!.frame.o.z) };
        });
        for (const [scale, vol] of scalesOf(asset)) {
          const junctions = samples.map(({ frameOf, pelvis }) => {
            const ends = f.parts.map((id) => {
              const segment = vol.body.find((q: Raw) => q.id === id);
              const { o, u, v, w } = frameOf(segment);
              const basis = new Matrix4().makeBasis(new Vector3(u.x, u.y, u.z), new Vector3(v.x, v.y, v.z), new Vector3(w.x, w.y, w.z)).setPosition(o.x - pelvis.x, o.y - pelvis.y, o.z - pelvis.z);
              const rings = loftRings(segment);
              const lift = (ring: readonly (readonly number[])[]) => ring.map(([x, y, z]) => new Vector3(x, y, z).applyMatrix4(basis));
              return { first: lift(rings[0]!), last: lift(rings.at(-1)!) };
            });
            return ends.slice(1).map((next, i) => ({ gap: Math.max(...next.first.map((point, k) => point.distanceTo(ends[i]!.last[k]!))), start: next.first[0]! }));
          });
          const travel = junctions[0]!.map((_, i) => Math.max(...junctions.map((sample) => sample[i]!.start.distanceTo(junctions[0]![i]!.start))));
          facts[`${pose.id}/${scale}`] = { coincident: junctions.every((sample) => sample.every(({ gap }) => gap < f.jointToleranceM)), moves: travel.map((value) => value > f.minimumTravelM) };
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "hornbeam-foliage": {
    subject: () => {
      const f = vectors.hedgeClipping, asset = catalogAsset(f.asset);
      const calm = evaluate(asset,{kind:"pose",pose:"calm"}), windy = evaluate(asset,{kind:"pose",pose:"windy"});
      const facts: Facts = {};
      for (const [index,scale] of (["50","100","200","500"] as const).entries()) {
        const vol = asset.volumes?.[scale];
        if (vol?.status !== "authored") throw new Error(scale);
        const leaves = vol.body.filter(q => q.id.startsWith("leaf-spray-") && !q.id.endsWith("-shoot"));
        expect(leaves.length).toBe(f.blades[index]);
        const exposed = new Set(vol.thermal.flatMap(q => "of" in q && q.region === "leaf-face" ? [q.of] : []));
        for (const leaf of leaves) expect(exposed.has(leaf.id)).toBe(true);
        facts[`${scale}/leaves`] = [leaves.length, leaves.every(leaf => exposed.has(leaf.id))];
        for (let i=1; i<=f.plants; i++) {
          const id = "block-"+i, bone = asset.rig.bones.find(q => q.id === id)!;
          expect(leaves.some(leaf => leaf.bone === id)).toBe(true);
          const tip = (state: typeof calm) => {
            const {o,u} = state.bones[id]!.frame;
            return new Vector3(o.x,o.y,o.z).addScaledVector(new Vector3(u.x,u.y,u.z),bone.lengthM);
          };
          const delta = tip(windy).sub(tip(calm));
          expect(Math.abs(delta.z)).toBeGreaterThan(Math.max(f.crosswindTipM,Math.abs(delta.x)));
          facts[`${scale}/${id}`] = { leaf: leaves.some(leaf => leaf.bone === id), sway: delta.z, crosswind: Math.abs(delta.z) > Math.max(f.crosswindTipM,Math.abs(delta.x)) };
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.hedgeClipping, asset = raw(f.asset);
      const calm = evaluate(asset, { kind: "pose", pose: "calm" }), windy = evaluate(asset, { kind: "pose", pose: "windy" });
      const facts: Facts = {};
      for (const scale of ["50", "100", "200", "500"]) {
        const vol = asset.volumes[scale];
        const leaves = vol.body.filter((q: Raw) => q.id.startsWith("leaf-spray-") && !q.id.endsWith("-shoot"));
        facts[`${scale}/leaves`] = [leaves.length, leaves.every((leaf: Raw) => tracesOf(vol.thermal, leaf.id, "leaf-face"))];
        for (let i = 1; i <= f.plants; i++) {
          const id = "block-" + i, bone = asset.rig.bones.find((q: Raw) => q.id === id);
          const tip = (state: ReturnType<typeof evaluate>) => {
            const { o, u } = state.bones[id]!.frame;
            return [o.x + u.x * bone.lengthM, o.y + u.y * bone.lengthM, o.z + u.z * bone.lengthM];
          };
          const [a, b] = [tip(windy), tip(calm)];
          const dx = a[0]! - b[0]!, dz = a[2]! - b[2]!;
          facts[`${scale}/${id}`] = { leaf: leaves.some((leaf: Raw) => leaf.bone === id), sway: dz, crosswind: Math.abs(dz) > Math.max(f.crosswindTipM, Math.abs(dx)) };
        }
      }
      return { projection: sorted(facts) };
    },
  },
  "gull-remiges": {
    subject: () => {
      const f = vectors.gullWing, asset = catalogAsset(f.asset), high = fineOf(asset);
      const bones = new Map(asset.rig.bones.map(b => [b.id,b]));
      const vector = (p: { x: number; y: number; z: number }) => new Vector3(p.x,p.y,p.z);
      const facts: Facts = {};
      for (const [pose, degrees] of [["standing",f.foldDeg],["gliding",f.glideDeg]] as const) {
        const state = evaluate(asset, { kind:"pose", pose }), tips: number[] = [];
        for (const side of ["n","f"]) {
          for (const [series,count,parent] of [["p",f.primaries,"hand"],["s",f.secondaries,"forearm"]] as const) {
            for (let i = 1; i <= count; i++) {
              const id = series+i+"-"+side;
              expect(bones.get(id)?.parent).toBe(parent+"-"+side);
              facts[`${id}/parent`] = bones.get(id)?.parent;
              for (const [scale, vol] of Object.entries(asset.volumes ?? {})) {
                if (vol.status !== "authored") throw new Error(id);
                expect(vol.structure.some(q => q.member === id), id).toBe(true);
                facts[`${id}/${scale}/member`] = vol.structure.some(q => q.member === id);
                if (!admits(high.body.find(q => q.bone === id), scale)) continue;
                const solid = vol.body.find(q => q.bone === id);
                expect(solid, id+" 1:"+scale).toBeDefined();
                expect(vol.thermal.some(q => "of" in q && q.of === solid!.id), id).toBe(true);
                facts[`${id}/${scale}/vane`] = [solid !== undefined, vol.thermal.some(q => "of" in q && q.of === solid!.id)];
              }
            }
          }
          const axis = (i: number) => vector(state.bones["p"+i+"-"+side]!.frame.u);
          expect(axis(1).angleTo(axis(f.primaries))*180/Math.PI).toBeCloseTo(degrees,5);
          facts[`${pose}/${side}/fan`] = axis(1).angleTo(axis(f.primaries))*180/Math.PI;
          const id = "p9-"+side, frame = state.bones[id]!.frame;
          tips.push(vector(frame.o).addScaledVector(vector(frame.u),bones.get(id)!.lengthM).z);
        }
        if (pose === "gliding") {
          const span = Math.abs(tips[1]!-tips[0]!);
          expect(span).toBeGreaterThan(f.minimumSpanM);
          expect(span).toBeLessThan(f.maximumSpanM);
          facts.span = span;
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const f = vectors.gullWing, asset = raw(f.asset), high = asset.volumes["50"];
      const bones = new Map<string, Raw>(asset.rig.bones.map((b: Raw) => [b.id, b]));
      const facts: Facts = {};
      for (const [pose] of [["standing"], ["gliding"]] as const) {
        const state = evaluate(asset, { kind: "pose", pose }), tips: number[] = [];
        for (const side of ["n", "f"]) {
          for (const [series, count] of [["p", f.primaries], ["s", f.secondaries]] as const) for (let i = 1; i <= count; i++) {
            const id = series + i + "-" + side;
            facts[`${id}/parent`] = bones.get(id)?.parent;
            for (const [scale, vol] of scalesOf(asset)) {
              facts[`${id}/${scale}/member`] = vol.structure.some((q: Raw) => q.member === id);
              if (!admits(high.body.find((q: Raw) => q.bone === id), scale)) continue;
              const solid = vol.body.find((q: Raw) => q.bone === id);
              facts[`${id}/${scale}/vane`] = [solid !== undefined, tracesOf(vol.thermal, solid?.id)];
            }
          }
          const [first, last] = [1, f.primaries].map((i) => state.bones[`p${i}-${side}`]!.frame.u);
          const cosine = (first!.x * last!.x + first!.y * last!.y + first!.z * last!.z) / (Math.hypot(first!.x, first!.y, first!.z) * Math.hypot(last!.x, last!.y, last!.z));
          facts[`${pose}/${side}/fan`] = Math.acos(Math.min(1, Math.max(-1, cosine))) * (180 / Math.PI);
          const frame = state.bones[`p9-${side}`]!.frame;
          tips.push(frame.o.z + frame.u.z * bones.get(`p9-${side}`)!.lengthM);
        }
        if (pose === "gliding") facts.span = Math.abs(tips[1]! - tips[0]!);
      }
      return { projection: sorted(facts) };
    },
  },
  "passenger-joints": {
    subject: () => {
      const facts: Facts = {};
      for (const p of vectors.passengers) {
        const asset = catalogAsset(p.asset), high = fineOf(asset);
        const parentOf = (id: string) => asset.rig.bones.find(b => b.id === id)?.parent;
        expect(parentOf(p.head)).toBe(p.neck);
        expect(parentOf(p.neck)).toBe(p.root);
        facts[`${p.asset}/parents`] = [parentOf(p.head), parentOf(p.neck)];
        for (const [scale, volume] of Object.entries(asset.volumes ?? {})) {
          expect(volume.status).toBe("authored");
          if (volume.status !== "authored") throw new Error(p.asset);
          for (const id of [p.neck, p.head, ...p.segments]) {
            const flesh = high.body.filter(s => carriedBy(s, id)), bones = high.structure.filter(s => s.member === id);
            if (flesh.length === 0 || flesh.some(s => admits(s, scale))) {
              expect(volume.body.some(s => carriedBy(s, id)), id+" 1:"+scale).toBe(true);
              facts[`${p.asset}/${scale}/${id}/body`] = volume.body.some(s => carriedBy(s, id));
            }
            if (bones.length === 0 || bones.some(s => admits(s, scale, s.part === "member"))) {
              expect(volume.structure.some(s => s.member === id), id+" 1:"+scale).toBe(true);
              facts[`${p.asset}/${scale}/${id}/structure`] = volume.structure.some(s => s.member === id);
            }
          }
          for (const [landmark, id] of p.outlets) {
            const anchor = asset.anchors.find(q => q.id === landmark)!;
            const outlet = volume.thermal.find(q => q.id === id);
            expect(anchor.bone).toBe(p.head);
            if (!outlet || !("bone" in outlet) || !outlet.transform?.translation) throw new Error(id);
            expect(outlet.bone).toBe(p.head);
            const distance = new Vector3(...outlet.transform.translation).distanceTo(new Vector3(anchor.x, anchor.y, anchor.z ?? 0));
            expect(distance, id).toBeLessThan(0.001);
            facts[`${p.asset}/${scale}/${id}`] = [anchor.bone, outlet.bone, distance];
          }
        }
      }
      return { projection: sorted(facts) };
    },
    oracle: () => {
      const facts: Facts = {};
      for (const p of vectors.passengers) {
        const asset = raw(p.asset), high = asset.volumes["50"];
        const parentOf = (id: string) => asset.rig.bones.find((b: Raw) => b.id === id)?.parent;
        facts[`${p.asset}/parents`] = [parentOf(p.head), parentOf(p.neck)];
        for (const [scale, volume] of scalesOf(asset)) {
          for (const id of [p.neck, p.head, ...p.segments]) {
            const flesh = high.body.filter((s: Raw) => (s.weights ? s.weights.some((w: Raw) => w.bone === id && w.weight > 0.5) : s.bone === id)), bones = high.structure.filter((s: Raw) => s.member === id);
            if (flesh.length === 0 || flesh.some((s: Raw) => admits(s, scale))) facts[`${p.asset}/${scale}/${id}/body`] = volume.body.some((s: Raw) => (s.weights ? s.weights.some((w: Raw) => w.bone === id && w.weight > 0.5) : s.bone === id));
            if (bones.length === 0 || bones.some((s: Raw) => admits(s, scale, s.part === "member"))) facts[`${p.asset}/${scale}/${id}/structure`] = volume.structure.some((s: Raw) => s.member === id);
          }
          for (const [landmark, id] of p.outlets) {
            const anchor = asset.anchors.find((q: Raw) => q.id === landmark);
            const outlet = volume.thermal.find((q: Raw) => q.id === id);
            const [x, y, z] = outlet.transform.translation as number[];
            facts[`${p.asset}/${scale}/${id}`] = [anchor.bone, outlet.bone, Math.hypot(x! - anchor.x, y! - anchor.y, z! - (anchor.z ?? 0))];
          }
        }
      }
      return { projection: sorted(facts) };
    },
  },
};

export default defineTestAdapter({ implementation: "typescript", scenarios: { ...kinematics, ...catalog1, ...catalog2 } });

