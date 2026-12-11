/** 🧊️ Chain state: one 3D chain feeds the elevation, front and plan views; absolute time, one-sided accelerations, respiration and scrubbing.
 *
 * THE REFERENCES are mathjs (the wrap of the clip phase, the blends and the interpolation numbers of the vectors) and `solveChain` of the rig (three-dimensional rotation of the bone frames, itself checked against numpy in `../🧊️lateral-spread`) and, for the invariance of the parent solid, the rest extents of the same shapes in the same pose without the child turned.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { floor, mod, add, multiply, round } from "mathjs";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { blendLoads, samplePose } from "../../🔨️modules/🎞️animation/🟦️.ts";
import { evaluate, restShapeDepth, sampleOf, shapeDepth } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { solveChain } from "../../🔨️modules/🦴️rig/🟦️.ts";
import { respirationOffsets, respirationState } from "../../🔨️modules/💨️transport/🫁️respiration/🟦️.ts";
import { depthOrder } from "../../🔨️modules/🎨️depiction/🧊️depth/🟦️.ts";
import { catalog, catalogIds, extentOf } from "../🧰️support/🧊️three-views/🟦️.ts";

const find = (id: string): Asset => catalog([id]).find((asset) => asset.id === id)!;
const select = (denominator: number) => ({ kind: "scale", scale: { denominator } }) as const;

type Placed = { id: string; parent: string | null; z?: number; abductionDeg?: number; twistDeg?: number };

/** 🦴️ The bone whose rest `z` moves `id` sideways along the lateral axis of the body: `z` is placed along the `w` of the parent, and the `w` of a parent is the lateral axis only while that parent and its ancestors stand in the sagittal rest placement, so the root is the first bone from the pelvis down to `id` that is abducted or twisted (a clavicle, an ilium: its own `z` lies in the sagittal frame of its parent), or `id` itself when none is. */
function sagittalRoot(asset: Asset, id: string): Placed {
  const byId = new Map((asset.rig.bones as unknown as Placed[]).map((bone) => [bone.id, bone] as const));
  const path: Placed[] = [];
  for (let bone = byId.get(id); bone !== undefined; bone = bone.parent === null ? undefined : byId.get(bone.parent)) path.unshift(bone);
  return path.find((bone) => (bone.abductionDeg ?? 0) !== 0 || (bone.twistDeg ?? 0) !== 0) ?? path.at(-1)!;
}


const names = <T extends { id: string }>(list: readonly T[]): string[] => list.map((item) => item.id);

const chainState = () => {
  const gull = find("herring-gull");
  for (const pose of gull.poses) {
    const query = { kind: "pose", pose: pose.id } as const;
    const state = evaluate(gull, query);
    const sample = sampleOf(gull, query);
    const chain = solveChain(gull.rig, sample.offsets, sample.root);
    for (const bone of gull.rig.bones) {
      const f = chain[bone.id]!.frame;
      const b = state.bones[bone.id]!;
      expect(b.frame.o).toEqual({ x: f.o[0], y: f.o[1], z: f.o[2] });
      expect(b.frame.w).toEqual({ x: f.w[0], y: f.w[1], z: f.w[2] });
      expect(b.tip.z).toBeCloseTo(f.o[2] + f.u[2] * bone.lengthM, 12);
      expect(b.origin.x).toBeCloseTo(f.o[0], 9);
      expect(b.origin.y).toBeCloseTo(f.o[1], 9);
    }
    for (const { anchor, z } of Object.values(state.anchors)) {
      const f = chain[anchor.bone]!.frame;
      expect(z).toBeCloseTo(f.o[2] + anchor.x * f.u[2] + anchor.y * f.v[2] + (anchor.z ?? 0) * f.w[2], 12);
    }
    expect(state.root).toEqual({ x: sample.root.x, y: sample.root.y, z: 0, angleDeg: sample.root.angleDeg });
  }
  const gliding = evaluate(gull, { kind: "pose", pose: "gliding" });
  expect(Math.max(...Object.values(gliding.bones).map((bone) => Math.abs(bone.tip.z)))).toBeGreaterThan(0.1);
  return { poses: names(gull.poses), bones: names(gull.rig.bones), wingSpread: true };
};

const lidExtent = (pose: string, view: "elevation" | "front" | "plan") => extentOf(evaluate(find("charcoal-grill"), { kind: "pose", pose }, select(50)).shapes[view].filter((shape) => shape.shape.id === "lid"), true)!;
const lidInvariance = () => {
  const views = (["elevation", "front", "plan"] as const).map((view) => {
    const closed = lidExtent("grilling-closed", view);
    const vented = lidExtent("embers-vents-low", view);
    for (const edge of ["minX", "maxX", "minY", "maxY"] as const) expect(Math.abs(closed[edge] - vented[edge]), `${view} ${edge}`).toBeLessThanOrEqual(1e-6);
    return view;
  });
  return { views, unchanged: true };
};

const canopyWidth = () => {
  const person = find("person-with-umbrella");
  let checked = 0;
  for (const pose of person.poses)
    for (const view of ["front", "plan"] as const) {
      const state = evaluate(person, { kind: "pose", pose: pose.id }, select(50));
      const canopy = state.shapes[view].filter((shape) => shape.shape.solid?.kind === "revolved" && shape.shape.solid.axisBone === "umbrella");
      const extent = extentOf(canopy, true);
      if (extent === undefined) continue;
      const lateral = view === "front" ? extent.maxX - extent.minX : extent.maxY - extent.minY;
      expect(lateral, `${view} ${pose.id}`).toBeLessThanOrEqual(person.dimensions.depthM + 0.01);
      checked++;
    }
  expect(checked).toBeGreaterThan(0);
  return { poses: names(person.poses), notWider: true };
};

const clipTimes = () => {
  const gull = find("herring-gull");
  const soar = evaluate(gull, { kind: "clip", clip: "soar", timeS: 9.5 });
  expect(soar.timeS).toBe(9.5);
  expect(soar.clipTimeS).toBeCloseTo(1.5, 12);
  expect(soar.cycle).toBe(2);
  const landing = evaluate(gull, { kind: "clip", clip: "landing", timeS: 99 });
  expect(landing.timeS).toBe(99);
  expect(landing.clipTimeS).toBe(3.2);
  return { soar: { timeS: soar.timeS, clipTimeS: round(soar.clipTimeS, 9), cycle: soar.cycle }, landing: { timeS: landing.timeS, clipTimeS: landing.clipTimeS } };
};

const accelerations = () => {
  const gull = find("herring-gull");
  const h = 1 / 240;
  const magnitude = (id: string, t: number): number => {
    const a = evaluate(gull, { kind: "clip", clip: "landing", timeS: t }).kinematics.segmentAccelerations[id]!;
    return Math.hypot(a.x, a.y, a.z);
  };
  const massed = gull.rig.bones.filter((bone) => (bone.mass?.kg ?? 0) > 0).map((bone) => bone.id);
  const scale = Math.max(...massed.flatMap((id) => [0, 0.4, 0.8, 1.6, 2.4, 3.2].map((t) => magnitude(id, t)))) || 1;
  for (const id of massed) {
    expect(Math.abs(magnitude(id, 0) - magnitude(id, 1.5 * h)), `${id} start`).toBeLessThanOrEqual(0.25 * scale);
    expect(Math.abs(magnitude(id, 3.2) - magnitude(id, 3.2 - 1.5 * h)), `${id} end`).toBeLessThanOrEqual(0.25 * scale);
  }
  for (const id of massed) expect(magnitude(id, 3.2 + 1), id).toBe(0);
  return { massed, continuous: true, heldAtZero: true };
};

const scrubbing = () => {
  const asset = find("herring-gull");
  const clone = JSON.parse(JSON.stringify(asset)) as Asset;
  const times = Array.from({ length: 20 }, (_, i) => i * 0.37);
  const play = times.map((t) => JSON.stringify(evaluate(asset, { kind: "clip", clip: "soar", timeS: t }, select(50)).bones));
  const scrub = [...times].reverse().map((t) => JSON.stringify(evaluate(clone, { kind: "clip", clip: "soar", timeS: t }, select(50)).bones)).reverse();
  expect(scrub).toEqual(play);
  return { times: times.length, equal: true };
};

const breathing = () => {
  const checked: string[] = [];
  for (const id of catalogIds()) {
    const asset = find(id);
    if (asset.thermal.respiration === undefined) continue;
    const pose = asset.presentation.defaultPose;
    const base = samplePose(asset, asset.poses.find((p) => p.id === pose)!);
    for (const timeS of [0.3, 0.9, 1.7, 2.6]) {
      const query = { kind: "pose", pose, timeS } as const;
      const respiration = respirationState(asset, query)!;
      const extra = respirationOffsets(asset, respiration);
      const state = evaluate(asset, query);
      for (const [id, add] of Object.entries(extra)) {
        const bone = asset.rig.bones.find((b) => b.id === id)!;
        if (bone.joint.type !== "revolute") continue;
        const expected = (base.offsets[id]?.angleDeg ?? 0) + (add.angleDeg ?? 0);
        const [min, max] = [bone.joint.minDeg ?? -Infinity, bone.joint.maxDeg ?? Infinity];
        expect(state.bones[id]!.offset.angleDeg, `${asset.id} ${id} @${timeS}`).toBeCloseTo(Math.min(Math.max(expected, min), max), 9);
        if ((add.angleDeg ?? 0) !== 0) checked.push(`${asset.id}/${id}`);
      }
    }
  }
  expect(checked.length).toBeGreaterThan(0);
  return { assets: drivenByRespiration(), keyedBones: [...new Set(checked)].length > 0 };
};

const load = (k: number) => ({ id: "l", kind: "carried", title: { en: "l", de: "l" }, bone: "torso", x: 0.1 * k, y: 0.2 * k, z: 0.3 * k, fxN: 10 * k, fyN: 20 * k, fzN: 30 * k, momentXNm: 4 * k, momentYNm: 5 * k, momentNm: 6 * k, distributed: { bone: "torso", fromM: 0, toM: 0.4, wxNPerM: 1 * k, wyNPerM: 2 * k, wzNPerM: 3 * k }, source: "illustrative" }) as const;
const unitBlend: Record<string, number> = { x: 0.1, y: 0.2, z: 0.3, fxN: 10, fyN: 20, fzN: 30, momentXNm: 4, momentYNm: 5, momentNm: 6, wxNPerM: 1, wyNPerM: 2, wzNPerM: 3 };
const BLENDED = { x: 0.2, y: 0.4, z: 0.6, fxN: 20, fyN: 40, fzN: 60, momentXNm: 8, momentYNm: 10, momentNm: 12, wxNPerM: 2, wyNPerM: 4, wzNPerM: 6 };

const blends = () => {
  const [mid] = blendLoads([load(1)], [load(3)], 0.5);
  const flat = { ...mid!, ...mid!.distributed } as unknown as Record<string, number>;
  for (const [key, value] of Object.entries(BLENDED)) expect(flat[key], key).toBeCloseTo(value, 9);
  const [faded] = blendLoads([load(2)], [], 0.25);
  expect(faded).toMatchObject({ fxN: 15, fyN: 30, fzN: 45, momentXNm: 6, momentYNm: 7.5, momentNm: 9, distributed: { wzNPerM: 4.5 } });
  return { blended: Object.fromEntries(Object.keys(BLENDED).map((key) => [key, round(flat[key]!, 9)])), faded: { fxN: faded!.fxN, fyN: faded!.fyN, fzN: faded!.fzN, momentXNm: faded!.momentXNm, momentYNm: faded!.momentYNm, momentNm: faded!.momentNm, wzNPerM: faded!.distributed!.wzNPerM } };
};

const restDepth = () => {
  const grill = find("charcoal-grill");
  const state = evaluate(grill, { kind: "pose", pose: "cold-closed" }, select(50));
  let shapes = 0;
  for (const view of ["elevation", "front", "plan"] as const)
    for (const { shape } of state.shapes[view]) {
      expect(shapeDepth(state, shape, view), `${view} ${shape.id}`).toBeCloseTo(restShapeDepth(grill, shape, view, state.representation), 9);
      shapes++;
    }
  return { shapes };
};

const rightNearer = () => {
  const person = JSON.parse(JSON.stringify(find("person-with-umbrella"))) as { rig: { bones: { id: string; z?: number }[] } } & Asset;
  const [rightRoot, leftRoot] = [sagittalRoot(person, "upper-arm-r"), sagittalRoot(person, "upper-arm-l")];
  expect([rightRoot.id, leftRoot.id], "the roots that carry the arms sideways").toEqual(["clavicle-r", "clavicle-l"]);
  rightRoot.z = -0.23;
  leftRoot.z = 0.23;
  const shapes = (person.representations["50"] as unknown as { geometry: { elevation: { id: string; bone: string }[] } }).geometry.elevation;
  const right = shapes.find((s) => s.bone === "upper-arm-r")! as Parameters<typeof restShapeDepth>[1];
  const left = shapes.find((s) => s.bone === "upper-arm-l")! as Parameters<typeof restShapeDepth>[1];
  expect(restShapeDepth(person, right, "elevation", { kind: "none" })).toBeGreaterThan(restShapeDepth(person, left, "elevation", { kind: "none" }) + 0.4);
  return { roots: [rightRoot.id, leftRoot.id], rightNearerByMoreThanM: 0.4 };
};

const OCCLUSION = [["herring-gull", "gliding"], ["tower-crane", "parked-weathervane"]] as const;
const occlusion = () => {
  const out: Record<string, boolean> = {};
  for (const [id, pose] of OCCLUSION) {
    const asset = find(id);
    for (const view of ["front", "plan"] as const) {
      const state = evaluate(asset, { kind: "pose", pose }, select(50));
      const items = state.shapes[view];
      const order = depthOrder(state, view, items);
      expect([...order].sort((a, b) => a - b)).toEqual(items.map((_, i) => i));
      expect(depthOrder(state, view, items)).toEqual(order);
      expect((evaluate(asset, { kind: "pose", pose }, select(50)).shapes[view] ?? []).length).toBe(items.length);
      out[`${id}/${pose}/${view}`] = true;
    }
  }
  const gull = find("herring-gull");
  const state = evaluate(gull, { kind: "pose", pose: "gliding" }, select(50));
  const heights = state.shapes.plan.filter((s) => s.shape.role !== "ground").map((s) => shapeDepth(state, s.shape, "plan"));
  expect(Math.max(...heights) - Math.min(...heights)).toBeGreaterThan(0.01);
  return { permutations: out, wingTipNearer: true };
};

const lateralRest = () => {
  const original = find("person-on-crutches");
  const moved = JSON.parse(JSON.stringify(original)) as Asset;
  const worldZ = (asset: Asset, id: string): number => {
    const byId = new Map(asset.rig.bones.map((bone) => [bone.id, bone] as const));
    let z = 0;
    for (let bone = byId.get(id); bone !== undefined; bone = bone.parent === null ? undefined : byId.get(bone.parent)) z += bone.z ?? 0;
    return z;
  };
  const limbs = (moved.rig.bones as unknown as Placed[]).filter((bone) => /^(arm|upper-arm|thigh)-[lr]$/.test(bone.id));
  expect(limbs.map((bone) => bone.id).sort(), "the limbs that are moved").toEqual(["arm-l", "arm-r", "thigh-l", "thigh-r"]);
  for (const limb of limbs) sagittalRoot(moved, limb.id).z = (limb.id.endsWith("-l") ? 1 : -1) * 0.2;
  expect(new Set(limbs.map((limb) => sagittalRoot(moved, limb.id).id)), "the roots of the limbs").toEqual(new Set(["clavicle-l", "clavicle-r", "ilium-l", "ilium-r"]));
  for (const representation of Object.values(moved.representations))
    if (representation.status === "authored")
      for (const view of ["elevation", "front", "plan"] as const)
        for (const shape of representation.geometry[view] ?? []) {
          const solid = shape.solid as { kind: string; axisBone?: string; axisZ?: number } | undefined;
          if (solid?.kind === "revolved") solid.axisZ = (solid.axisZ ?? 0) + worldZ(original, solid.axisBone!) - worldZ(moved, solid.axisBone!);
        }
  let lateral = 0;
  for (const pose of original.poses)
    for (const view of ["elevation", "front", "plan"] as const) {
      const a = extentOf(evaluate(original, { kind: "pose", pose: pose.id }, select(50)).shapes[view], true)!;
      const b = extentOf(evaluate(moved, { kind: "pose", pose: pose.id }, select(50)).shapes[view], true)!;
      const edges = { elevation: ["minX", "maxX", "minY", "maxY"], front: ["minY", "maxY"], plan: ["minX", "maxX"] }[view] as readonly ("minX" | "maxX" | "minY" | "maxY")[];
      for (const edge of edges) expect(Math.abs(a[edge] - b[edge]), `${pose.id} ${view} ${edge}`).toBeLessThanOrEqual(1e-6);
      if (view !== "elevation") lateral = Math.max(lateral, ...(view === "front" ? (["minX", "maxX"] as const) : (["minY", "maxY"] as const)).map((edge) => Math.abs(a[edge] - b[edge])));
    }
  expect(lateral, "the lateral extents move with the limbs").toBeGreaterThan(0.05);
  return { poses: names(original.poses), limbs: limbs.map((bone) => bone.id).sort(), sideUnchanged: true, lateralMoves: true };
};

const bones = (id: string) => find(id).rig.bones.map((bone) => bone.id);
const poses = (id: string) => find(id).poses.map((pose) => pose.id);
function drivenByRespiration(): string[] {
  return catalogIds().flatMap((id) => (find(id).thermal.respiration === undefined ? [] : [id]));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "solved-chain": {
      subject: () => ({ projection: chainState() }),
      oracle: () => ({ projection: { poses: poses("herring-gull"), bones: bones("herring-gull"), wingSpread: true } }),
    },
    "parent-solid-unchanged": {
      subject: () => ({ projection: lidInvariance() }),
      oracle: () => ({ projection: { views: ["elevation", "front", "plan"], unchanged: true } }),
    },
    "revolved-radius": {
      subject: () => ({ projection: canopyWidth() }),
      oracle: () => ({ projection: { poses: poses("person-with-umbrella"), notWider: true } }),
    },
    "time-and-phase": {
      subject: () => ({ projection: clipTimes() }),
      oracle: () => ({ projection: { soar: { timeS: 9.5, clipTimeS: round(mod(9.5, 4), 9), cycle: floor(9.5 / 4) }, landing: { timeS: 99, clipTimeS: 3.2 } } }),
    },
    "continuous-accelerations": {
      subject: () => ({ projection: accelerations() }),
      oracle: () => ({ projection: { massed: find("herring-gull").rig.bones.filter((bone) => (bone.mass?.kg ?? 0) > 0).map((bone) => bone.id), continuous: true, heldAtZero: true } }),
    },
    "scrubbing-equals-playing": {
      subject: () => ({ projection: scrubbing() }),
      oracle: () => ({ projection: { times: 20, equal: true } }),
    },
    "breathing": {
      subject: () => ({ projection: breathing() }),
      oracle: () => ({ projection: { assets: drivenByRespiration(), keyedBones: true } }),
    },
    "blended-loads": {
      subject: () => ({ projection: blends() }),
      oracle: () => ({
        projection: {
          blended: Object.fromEntries(Object.keys(BLENDED).map((key) => [key, round(multiply(unitBlend[key]!, add(1, multiply(0.5, 2))) as number, 9)])),
          faded: { fxN: 15, fyN: 30, fzN: 45, momentXNm: 6, momentYNm: 7.5, momentNm: 9, wzNPerM: 4.5 },
        },
      }),
    },
    "rest-depth": {
      subject: () => ({ projection: restDepth() }),
      oracle: () => {
        const state = evaluate(find("charcoal-grill"), { kind: "pose", pose: "cold-closed" }, select(50));
        return { projection: { shapes: state.shapes.elevation.length + state.shapes.front.length + state.shapes.plan.length } };
      },
    },
    "right-nearer-than-left": {
      subject: () => ({ projection: rightNearer() }),
      oracle: () => ({ projection: { roots: ["clavicle-r", "clavicle-l"], rightNearerByMoreThanM: 0.4 } }),
    },
    "occlusion-order": {
      subject: () => ({ projection: occlusion() }),
      oracle: () => ({ projection: { permutations: Object.fromEntries(OCCLUSION.flatMap(([id, pose]) => (["front", "plan"] as const).map((view) => [`${id}/${pose}/${view}`, true] as const))), wingTipNearer: true } }),
    },
    "lateral-rest-z": {
      subject: () => ({ projection: lateralRest() }),
      oracle: () => ({ projection: { poses: poses("person-on-crutches"), limbs: ["arm-l", "arm-r", "thigh-l", "thigh-r"], sideUnchanged: true, lateralMoves: true } }),
    },
  },
});
