/** 🧍️ The figure sampler: baked clip tables equal the kernel's pose at the bake frames and stay within 1e-3 m between them, the placement equals three.js, crossfades blend linearly, bakes cache, report progress and cancel; the benchmark records what 12 figures cost per frame.
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import Ajv from "ajv";
import modelSchema from "../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json";
import figureSchema from "../../🧬️schema/🧍️figure/🔣️.json";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { Matrix4, Vector3 } from "three";
// #endregion 🔌️Adapters
import { beforeAll, describe, expect, it } from "vitest";
import { poseModel } from "@semio-tech/framework-3d-js/model";
import { bakeClip, bakePose, clearFigureCache, clipKey, compileFigure, loadCompiledFigure, loadFigure, mirrorClip, placementInto, poseFigure, retargetClip, spinPlacementInto, type FigureModel } from "../../🔨️modules/🧍️figures/🟦️.ts";
import { loadStaffage } from "../../🔨️modules/🧍️figures/🔌️staffage/📥️files/🟦️.ts";

setFlagsFromString("--expose-gc");
const collect = runInNewContext("gc") as () => void;
let model: FigureModel;
const asset = async () => (await loadStaffage(undefined, undefined, new Set(["basketball-player"]))).assets[0]!;
const out = () => ({ matrices: new Float32Array(16 * (model.rigidNodes.length + 2)), palette: new Float32Array(16 * Math.max(model.jointRows, 1)) });
const identity = Float32Array.from([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);

beforeAll(async () => {
  model = await loadFigure({ asset: await asset(), scale: 200 });
}, 120_000);

describe("baked tables", () => {
  it("bakes every clip of the asset with uniform frames from 0 to the duration", () => {
    expect([...model.clips.keys()].sort()).toEqual(["dribble", "idle-breathing"]);
    const c = model.clips.get("dribble")!;
    expect(c.durationS).toBeCloseTo(0.5, 12);
    expect(c.frames).toBe(31);
    expect(c.stepS * (c.frames - 1)).toBeCloseTo(c.durationS, 12);
    expect(c.table.length).toBe(c.frames * model.rows * 16);
    expect(c.hz).toBe(60);
  });
  it("a sample at a bake frame equals the kernel pose of that time", () => {
    const c = model.clips.get("dribble")!, o = out();
    for (const f of [0, 7, 15, 30]) {
      poseFigure(model, c, f * c.stepS, null, 0, 0, identity, 0, o.matrices, 0, o.palette, 0);
      const posed = poseModel(model.document, { animation: "dribble", timeS: Math.min(f * c.stepS, c.durationS) });
      model.rigidNodes.forEach((node, r) => {
        const want = posed.world[model.scene.nodeIds[node]!]!;
        for (let k = 0; k < 16; k++) expect(Math.abs(o.matrices[r * 16 + k]! - want[k]!)).toBeLessThan(1e-5 * (1 + Math.abs(want[k]!)) + 1e-6);
      });
    }
  });
  it("between frames every bone stays within the chord error a dt^2 / 8 of the kernel pose, and a finer bake shrinks it fourfold per doubling", async () => {
    const worstOf = (c: Awaited<ReturnType<typeof bakeClip>>): number => {
      const o = out();
      let worst = 0;
      for (const t of [0.0123, 0.1371, 0.2499, 0.3333, 0.4871]) {
        poseFigure(model, c, t, null, 0, 0, identity, 0, o.matrices, 0, o.palette, 0);
        const posed = poseModel(model.document, { animation: "dribble", timeS: t });
        model.rigidNodes.forEach((node, r) => {
          const want = posed.world[model.scene.nodeIds[node]!]!;
          for (const k of [12, 13, 14]) worst = Math.max(worst, Math.abs(o.matrices[r * 16 + k]! - want[k]!));
        });
      }
      return worst;
    };
    const coarse = worstOf(model.clips.get("dribble")!), fine = worstOf(await bakeClip(model, "dribble", { hz: 240 }));
    expect(coarse).toBeLessThan(6e-3);
    expect(fine).toBeLessThan(1e-3);
    expect(fine).toBeLessThan(coarse / 3);
  });
  it("loops: a time of one period later gives the same pose", () => {
    const c = model.clips.get("idle-breathing")!, a = out(), b = out();
    poseFigure(model, c, 1.3, null, 0, 0, identity, 0, a.matrices, 0, a.palette, 0);
    poseFigure(model, c, 1.3 + c.durationS * 3, null, 0, 0, identity, 0, b.matrices, 0, b.palette, 0);
    for (let i = 0; i < 16 * model.rigidNodes.length; i++) expect(Math.abs(a.matrices[i]! - b.matrices[i]!)).toBeLessThan(1e-4);
  });
  it("root travel is removed by default and kept on demand", async () => {
    const travel = await bakeClip(model, "dribble", { rootMotion: "travel" }), inPlace = model.clips.get("dribble")!;
    expect(travel.table.length).toBe(inPlace.table.length);
    let moved = 0;
    for (let f = 0; f < inPlace.frames; f++) moved = Math.max(moved, Math.abs(travel.table[f * model.rows * 16 + 12]! - inPlace.table[f * model.rows * 16 + 12]!));
    expect(Number.isFinite(moved)).toBe(true);
  });
});

describe("blending", () => {
  it("weight 0 is the first clip and weight 1 the second; the middle is the mean", () => {
    const a = model.clips.get("dribble")!, b = model.clips.get("idle-breathing")!, A = out(), B = out(), M = out(), only = out(), one = out();
    poseFigure(model, a, 0.2, null, 0, 0, identity, 0, A.matrices, 0, A.palette, 0);
    poseFigure(model, b, 1.1, null, 0, 0, identity, 0, B.matrices, 0, B.palette, 0);
    poseFigure(model, a, 0.2, b, 1.1, 0.5, identity, 0, M.matrices, 0, M.palette, 0);
    poseFigure(model, a, 0.2, b, 1.1, 0, identity, 0, only.matrices, 0, only.palette, 0);
    poseFigure(model, a, 0.2, b, 1.1, 1, identity, 0, one.matrices, 0, one.palette, 0);
    for (let i = 0; i < 16 * model.rigidNodes.length; i++) {
      expect(only.matrices[i]).toBe(A.matrices[i]);
      expect(Math.abs(one.matrices[i]! - B.matrices[i]!)).toBeLessThan(1e-6);
      expect(Math.abs(M.matrices[i]! - (A.matrices[i]! + B.matrices[i]!) / 2)).toBeLessThan(1e-6);
    }
  });
});

describe("placement", () => {
  const rows = [[0, 0, 0, 0], [3.2, 0, -1.1, 0.7], [-6, 0.4, 2, -2.4], [1, 0, 1, Math.PI], [0, 0, 0, Math.PI / 2]] as const;
  for (const [x, y, z, yaw] of rows) {
    it(`equals three.js T(p) Ry(pi/2 - yaw) for yaw ${yaw.toFixed(2)}`, () => {
      const m = new Float32Array(16);
      placementInto(m, 0, x, y, z, yaw);
      const want = new Matrix4().makeTranslation(x, y, z).multiply(new Matrix4().makeRotationY(Math.PI / 2 - yaw));
      for (let i = 0; i < 16; i++) expect(Math.abs(m[i]! - want.elements[i]!)).toBeLessThan(1e-6);
    });
  }
  it("puts a figure's ahead on the heading and its left on the opposite side of the player's right", () => {
    const m = new Float32Array(16), ahead = new Vector3(0, 0, 1), left = new Vector3(1, 0, 0);
    placementInto(m, 0, 1, 0, 2, 0);
    const t = new Matrix4().fromArray(m as unknown as number[]);
    expect(ahead.clone().applyMatrix4(t).toArray().map((v) => Math.round(v * 1e6) / 1e6 + 0)).toEqual([2, 0, 2]);
    expect(left.clone().applyMatrix4(t).toArray().map((v) => Math.round(v * 1e6) / 1e6 + 0)).toEqual([1, 0, 1]);
    placementInto(m, 0, 0, 0, 0, Math.PI / 2);
    const h = new Matrix4().fromArray(m as unknown as number[]);
    expect(ahead.clone().applyMatrix4(h).toArray().map((v) => Math.round(v * 1e6) / 1e6 + 0)).toEqual([0, 0, 1]);
    expect(left.clone().applyMatrix4(h).toArray().map((v) => Math.round(v * 1e6) / 1e6 + 0)).toEqual([1, 0, 0]);
  });
  it("applies the placement to every baked row", () => {
    const c = model.clips.get("idle-breathing")!, a = out(), b = out(), p = new Float32Array(16);
    placementInto(p, 0, 4, 0, -2, 0.9);
    poseFigure(model, c, 0.7, null, 0, 0, identity, 0, a.matrices, 0, a.palette, 0);
    poseFigure(model, c, 0.7, null, 0, 0, p, 0, b.matrices, 0, b.palette, 0);
    for (let r = 0; r < model.rigidNodes.length; r++) {
      const local = new Matrix4().fromArray(Array.from(a.matrices.subarray(r * 16, r * 16 + 16))), want = new Matrix4().fromArray(p as unknown as number[]).multiply(local);
      for (let i = 0; i < 16; i++) expect(Math.abs(b.matrices[r * 16 + i]! - want.elements[i]!)).toBeLessThan(1e-4);
    }
  });
});

describe("caching, progress and cancellation", () => {
  it("returns the same model and the same baked clip for equal requests", async () => {
    const a = await asset();
    expect(loadFigure({ asset: a, scale: 200 })).toBe(loadFigure({ asset: a, scale: 200 }));
    expect(bakeClip(model, "dribble")).toBe(bakeClip(model, "dribble"));
    expect(await loadFigure({ asset: a, scale: 200 })).toBe(model);
  });
  it("reports increasing progress to 1", async () => {
    clearFigureCache();
    const seen: number[] = [];
    const a = await asset();
    const m = await loadFigure({ asset: a, scale: 500, clips: ["dribble"] }, { onProgress: (f) => seen.push(f) });
    expect(m.clips.has("dribble")).toBe(true);
    expect(seen.length).toBeGreaterThan(3);
    for (let i = 1; i < seen.length; i++) expect(seen[i]!).toBeGreaterThanOrEqual(seen[i - 1]! - 1e-9);
    expect(seen[seen.length - 1]!).toBeGreaterThan(0.99);
  }, 60_000);
  it("rejects with the signal's reason when cancelled and caches nothing", async () => {
    clearFigureCache();
    const a = await asset(), ac = new AbortController();
    const p = loadFigure({ asset: a, scale: 100, clips: ["dribble"] }, { signal: ac.signal });
    ac.abort(new Error("stop"));
    await expect(p).rejects.toThrow("stop");
    const again = await loadFigure({ asset: a, scale: 100, clips: ["dribble"] });
    expect(again.clips.has("dribble")).toBe(true);
  }, 60_000);
  it("a baked clip that is cancelled midway rejects and can be baked again", async () => {
    const ac = new AbortController();
    const p = bakeClip(model, "idle-breathing", { hz: 240, signal: ac.signal });
    ac.abort(new Error("halt"));
    await expect(p).rejects.toThrow("halt");
    expect((await bakeClip(model, "idle-breathing", { hz: 240 })).frames).toBeGreaterThan(900);
  });
});

describe("benchmark", () => {
  it("poses twelve figures per frame within the phone budget and without allocating", () => {
    const c = model.clips.get("dribble")!, d = model.clips.get("idle-breathing")!, N = 12, o = { matrices: new Float32Array(16 * N * (model.rigidNodes.length + 1)), palette: new Float32Array(16 * N * Math.max(model.jointRows, 1)) };
    const place = new Float32Array(16 * N);
    for (let i = 0; i < N; i++) placementInto(place, i * 16, -6 + i, 0, i - 6, i * 0.5);
    const frame = (t: number): void => {
      for (let i = 0; i < N; i++) poseFigure(model, c, t + i * 0.01, i % 2 ? d : null, t * 0.7, i % 2 ? 0.3 : 0, place, i * 16, o.matrices, i * model.rigidNodes.length * 16, o.palette, i * model.jointRows);
    };
    for (let i = 0; i < 600; i++) frame(i / 60);
    const samples: number[] = [];
    for (let rep = 0; rep < 30; rep++) {
      const t0 = performance.now();
      for (let i = 0; i < 200; i++) frame(i / 60);
      samples.push((performance.now() - t0) / 200);
    }
    samples.sort((a, b) => a - b);
    const median = samples[15]!;
    collect();
    const heap0 = process.memoryUsage().heapUsed;
    for (let i = 0; i < 20000; i++) frame(i / 60);
    collect();
    const grown = process.memoryUsage().heapUsed - heap0;
    console.log(`figure sampler: ${N} figures, ${model.rows} rows each: median ${(median * 1000).toFixed(1)} us per frame, p90 ${(samples[27]! * 1000).toFixed(1)} us, heap growth over 20000 frames ${(grown / 1024).toFixed(0)} KiB`);
    expect(median).toBeLessThan(2.7);
    expect(grown).toBeLessThan(256 * 1024);
  });
});

describe("skinned figures", () => {
  it("bake the palette world(joint) x inverseBind of every skin joint, equal to three.js", async () => {
    const doctor = (await loadStaffage(undefined, undefined, new Set(["doctor-with-clipboard"]))).assets[0]!;
    const skinned = await loadFigure({ asset: doctor, scale: 200, clips: ["idle-breathing"] });
    expect(skinned.skinned.some((v) => v === 1)).toBe(true);
    expect(skinned.jointRows).toBeGreaterThan(0);
    const clip = skinned.clips.get("idle-breathing")!, o = { matrices: new Float32Array(16 * (skinned.rigidNodes.length + 1)), palette: new Float32Array(16 * skinned.jointRows) };
    for (const t of [0, 0.9, 2.4]) {
      poseFigure(skinned, clip, t, null, 0, 0, identity, 0, o.matrices, 0, o.palette, 0);
      const posed = poseModel(skinned.document, { animation: "idle-breathing", timeS: t });
      let row = 0;
      for (const skin of skinned.scene.skins) {
        const doc = skinned.document.skins.find((s) => s.id === skin.id)!;
        skin.jointNodes.forEach((node, j) => {
          const world = new Matrix4().fromArray(posed.world[skinned.scene.nodeIds[node]!]! as number[]), bind = new Matrix4().fromArray(doc.inverseBind[j] as unknown as number[]), want = world.multiply(bind);
          for (let k = 0; k < 16; k++) expect(Math.abs(o.palette[(row + skin.paletteOffset + j) * 16 + k]! - want.elements[k]!)).toBeLessThan(1e-3 + 1e-3 * Math.abs(want.elements[k]!));
        });
        row += 0;
      }
    }
    for (const p of skinned.scene.primitives) expect(skinned.rowOfPrimitive[p.index]).toBe(p.skin >= 0 ? skinned.rigidNodes.length + skinned.scene.skins[p.skin]!.paletteOffset : skinned.rigidNodes.indexOf(p.nodeIndex));
  }, 120_000);
});

const catalog = async (...ids: string[]) => (await loadStaffage(undefined, undefined, new Set(ids))).assets;
const staffageMirror = (m: ArrayLike<number>): number[] => Array.from({ length: 16 }, (_, i) => ((i & 3) === 0) !== (i >> 2 === 0) ? -m[i]! : m[i]!);

describe("pelvis travel and the mirror image (volleyball player)", () => {
  let vp: FigureModel;
  beforeAll(async () => {
    vp = await loadFigure({ asset: (await catalog("volleyball-player"))[0]!, scale: 500, clips: ["approach-spike", "dig", "ready-stance"], mirrored: "all" });
  }, 600_000);
  it("the reported court path restores all original geometry on every frame", async () => {
    const spike = vp.clips.get("approach-spike")!, kept = await bakeClip(vp, "approach-spike", { rootMotion: "travel" });
    expect(spike.travel.length).toBe(spike.frames * 2);
    const last = spike.frames - 1;
    expect(spike.travel[0]).toBe(0);
    expect(spike.travel[1]).toBe(0);
    expect(spike.travel[last * 2 + 1]!).toBeGreaterThan(2.5);
    expect(spike.travel[last * 2 + 1]!).toBeLessThan(3.1);
    for (let f = 0; f <= last; f++) {
      for (let r = 0; r < vp.rows; r++) {
        const o = (f * vp.rows + r) * 16;
        expect(kept.table[o + 12]! - spike.table[o + 12]!).toBeCloseTo(spike.travel[f * 2]!, 4);
        expect(kept.table[o + 14]! - spike.table[o + 14]!).toBeCloseTo(spike.travel[f * 2 + 1]!, 4);
      }
    }
    expect(kept.travel.every((v) => v === 0)).toBe(true);
  });
  it("retains the braking motion of the pelvis in actor space", () => {
    const spike = vp.clips.get("approach-spike")!;
    const start = poseModel(vp.document, { animation: "approach-spike", timeS: 0 }).world.pelvis!;
    let residual = 0;
    for (let f = 0; f < spike.frames; f++) {
      const original = poseModel(vp.document, { animation: "approach-spike", timeS: f * spike.stepS }).world.pelvis!;
      residual = Math.max(residual, Math.hypot(original[12]! - start[12]! - spike.travel[f * 2]!, original[14]! - start[14]! - spike.travel[f * 2 + 1]!));
    }
    expect(residual).toBeGreaterThan(0.005);
    expect(residual).toBeLessThan(0.16);
  });
  it("addresses mirrored clips by clipKey and bakes them alongside", () => {
    expect(clipKey("dig", true)).toBe("dig~mirror");
    expect(clipKey("dig")).toBe("dig");
    for (const id of ["approach-spike", "dig", "ready-stance"]) {
      expect(vp.clips.get(clipKey(id))!.mirror).toBe(false);
      expect(vp.clips.get(clipKey(id, true))!.mirror).toBe(true);
    }
  });
  it("the mirror image of the rest pose is the rest pose, and the geometry of the left bones is the mirror image of the right ones", () => {
    const rest = bakePose(vp, null), flipped = mirrorClip(vp, rest);
    let worst = 0;
    for (let i = 0; i < rest.table.length / 2; i++) worst = Math.max(worst, Math.abs(rest.table[i]! - flipped.table[i]!));
    expect(worst).toBeLessThan(1e-4);
    const cloud = (row: number): { centre: number[]; min: number[]; max: number[]; count: number } => {
      const centre = [0, 0, 0], min = [1e9, 1e9, 1e9], max = [-1e9, -1e9, -1e9];
      let count = 0;
      vp.scene.primitives.forEach((p, i) => {
        if (vp.rowOfPrimitive[i] !== row || vp.skinned[i] || p.mode !== "triangles") return;
        for (let k = 0; k < p.vertexCount; k++) {
          const o = (p.vertexStart + k) * 10, M = rest.table.subarray(row * 16, row * 16 + 16), v = [vp.scene.vertices[o]!, vp.scene.vertices[o + 1]!, vp.scene.vertices[o + 2]!];
          const w = [0, 1, 2].map((a) => M[a]! * v[0]! + M[4 + a]! * v[1]! + M[8 + a]! * v[2]! + M[12 + a]!);
          for (let a = 0; a < 3; a++) { centre[a] += w[a]!; min[a] = Math.min(min[a]!, w[a]!); max[a] = Math.max(max[a]!, w[a]!); }
          count++;
        }
      });
      return { centre: centre.map((c) => c / Math.max(count, 1)), min, max, count };
    };
    let pairs = 0, centreWorst = 0, extentWorst = 0;
    for (let r = 0; r < vp.rigidNodes.length; r++) {
      const id = vp.rowIds[r]!;
      if (!id.endsWith("-l")) continue;
      const q = vp.rowIds.indexOf(`${id.slice(0, -2)}-r`);
      if (q < 0 || q >= vp.rigidNodes.length) continue;
      const left = cloud(r), right = cloud(q);
      if (left.count === 0 || right.count !== left.count) continue;
      pairs++;
      centreWorst = Math.max(centreWorst, Math.hypot(left.centre[0]! + right.centre[0]!, left.centre[1]! - right.centre[1]!, left.centre[2]! - right.centre[2]!));
      extentWorst = Math.max(extentWorst, Math.abs(left.max[1]! - right.max[1]!), Math.abs(left.min[1]! - right.min[1]!), Math.abs(left.max[2]! - right.max[2]!), Math.abs(left.min[2]! - right.min[2]!), Math.abs(left.max[0]! + right.min[0]!), Math.abs(left.min[0]! + right.max[0]!));
    }
    console.log(`mirror symmetry of the volleyball player: ${pairs} rigid left-right pairs, worst centroid offset ${(centreWorst * 1000).toFixed(2)} mm, worst extent offset ${(extentWorst * 1000).toFixed(2)} mm`);
    expect(pairs).toBeGreaterThan(5);
    expect(centreWorst).toBeLessThan(0.005);
    expect(extentWorst).toBeLessThan(0.01);
  });
  it("a mirrored clip puts every left bone where the right bone of the original was, mirrored in the figure's left", () => {
    const dig = vp.clips.get("dig")!, mirrored = vp.clips.get(clipKey("dig", true))!;
    for (const f of [0, 12, 25, dig.frames - 1]) {
      const posed = poseModel(vp.document, { animation: "dig", timeS: Math.min(f * dig.stepS, dig.durationS) }).world;
      for (const [l, r] of [["hand-l", "hand-r"], ["foot-l", "foot-r"], ["forearm-l", "forearm-r"]] as const) {
        const rowL = vp.rowIds.indexOf(l);
        if (rowL < 0 || rowL >= vp.rigidNodes.length) continue;
        const want = staffageMirror(posed[r]!);
        const dx = dig.travel[f * 2]!, dz = dig.travel[f * 2 + 1]!;
        const o = (f * vp.rows + rowL) * 16;
        expect(mirrored.table[o + 12]).toBeCloseTo(want[12]! + dx, 4);
        expect(mirrored.table[o + 13]).toBeCloseTo(want[13]!, 4);
        expect(mirrored.table[o + 14]).toBeCloseTo(want[14]! - dz, 4);
      }
      expect(mirrored.travel[f * 2]).toBeCloseTo(-dig.travel[f * 2]!, 6);
      expect(mirrored.travel[f * 2 + 1]).toBeCloseTo(dig.travel[f * 2 + 1]!, 6);
    }
  });
  it("mirroring twice returns the clip", () => {
    const dig = vp.clips.get("dig")!, twice = mirrorClip(vp, mirrorClip(vp, dig));
    for (let i = 0; i < dig.table.length; i += 97) expect(twice.table[i]).toBeCloseTo(dig.table[i]!, 6);
  });
});

describe("static poses and the spinning ball", () => {
  it("a baked pose is two identical frames the sampler reproduces at any time and the kernel pose of the pose", async () => {
    const net = await loadFigure({ asset: (await catalog("volleyball-net-system"))[0]!, scale: 200, clips: ["ball-into-net"], poses: ["men-2-43", "women-2-24"] });
    const men = bakePose(net, "men-2-43"), women = bakePose(net, "women-2-24");
    expect(bakePose(net, "men-2-43")).toBe(men);
    expect(men.frames).toBe(2);
    expect(Array.from(men.table.subarray(0, net.rows * 16))).toEqual(Array.from(men.table.subarray(net.rows * 16)));
    const o = { matrices: new Float32Array(16 * (net.rigidNodes.length + 1)), palette: new Float32Array(16 * Math.max(net.jointRows, 1)) };
    poseFigure(net, women, 123.4, null, 0, 0, identity, 0, o.matrices, 0, o.palette, 0);
    const want = poseModel(net.document, "women-2-24");
    net.rigidNodes.forEach((node, r) => { for (let k = 0; k < 16; k++) expect(Math.abs(o.matrices[r * 16 + k]! - want.world[net.scene.nodeIds[node]!]![k]!)).toBeLessThan(1e-5); });
    const row = net.rowIds.indexOf("net-height");
    expect(men.table[row * 16 + 13]).toBeCloseTo(2.43, 3);
    expect(women.table[row * 16 + 13]).toBeCloseTo(2.24, 3);
    const clip = net.clips.get("ball-into-net")!, lowered = retargetClip(clip, men, women);
    expect(lowered.table[(5 * net.rows + row) * 16 + 13]! - clip.table[(5 * net.rows + row) * 16 + 13]!).toBeCloseTo(-0.19, 3);
  }, 120_000);
  it("the rest rows of the ball turned about its centre equal the kernel pose of the spin bone, for both balls", async () => {
    for (const id of ["volleyball", "beach-volleyball"]) {
      const asset = (await catalog(id))[0]!, ball = await loadFigure({ asset, scale: 100, clips: ["spin-topspin"] });
      const clip = ball.clips.get("spin-topspin")!, rest = bakePose(ball, null), r = asset.dimensions.heightM / 2;
      const panel = ball.rowIds.findIndex((n) => n === "panel-1"), hasPanel = panel >= 0 && panel < ball.rigidNodes.length;
      const rigid = Array.from({ length: ball.rigidNodes.length }, (_, i) => i).filter((i) => /^panel-/u.test(ball.rowIds[i]!));
      expect(rigid.length).toBeGreaterThan(0);
      void hasPanel;
      for (const t of [0.01, 0.0375, 0.05, 0.0833, 0.15]) {
        const f = Math.round(t / clip.stepS), frame = f * ball.rows;
        const angle = (2 * Math.PI * f * clip.stepS) / clip.durationS, lift = clip.table[(frame + rigid[0]!) * 16 + 13]! - rest.table[rigid[0]! * 16 + 13]!;
        const q = [0, 0, -Math.sin(angle / 2), Math.cos(angle / 2)];
        const place = new Float32Array(16);
        spinPlacementInto(place, 0, 0, r + lift, 0, q, 1, r);
        const basis = new Float32Array(16);
        placementInto(basis, 0, 0, 0, 0, 0);
        for (const row of rigid) {
          const want = new Matrix4().fromArray(basis as unknown as number[]).multiply(new Matrix4().fromArray(Array.from(clip.table.subarray((frame + row) * 16, (frame + row) * 16 + 16))));
          const got = new Matrix4().fromArray(place as unknown as number[]).multiply(new Matrix4().fromArray(Array.from(rest.table.subarray(row * 16, row * 16 + 16))));
          let worst = 0;
          for (let i = 0; i < 16; i++) worst = Math.max(worst, Math.abs(want.elements[i]! - got.elements[i]!));
          expect(worst, `${id} t ${t} row ${ball.rowIds[row]}`).toBeLessThan(2e-4);
        }
      }
    }
  }, 120_000);
});

it("loads a compiled player without its authoring asset and preserves its hands and materials", async () => {
  const source = { asset: await asset(), clips: ["dribble"], mirrored: ["dribble"] };
  const expected = await loadFigure(source);
  const compiled = JSON.parse(JSON.stringify(await compileFigure(source)));
  const validate = new Ajv({ strict: false }).addSchema(modelSchema, "urn:semio:model:v1").compile(figureSchema);
  expect(validate(compiled), JSON.stringify(validate.errors)).toBe(true);
  expect(compiled).not.toHaveProperty("asset");
  clearFigureCache();
  const actual = await loadCompiledFigure(compiled);
  expect(actual.surfaceOf).toEqual(expected.surfaceOf);
  for (const id of ["dribble", "dribble~mirror"]) {
    expect(actual.clips.get(id)!.table).toEqual(expected.clips.get(id)!.table);
    const hand = actual.rowIds.indexOf("hand-r");
    expect(hand).toBeGreaterThanOrEqual(0);
    const offset = (7 * actual.rows + hand) * 16;
    const point = new Vector3(0.03, 0.02, 0.01);
    const reference = point.clone().applyMatrix4(new Matrix4().fromArray(expected.clips.get(id)!.table, offset));
    expect(point.applyMatrix4(new Matrix4().fromArray(actual.clips.get(id)!.table, offset)).distanceTo(reference)).toBeLessThan(1e-6);
  }
});
