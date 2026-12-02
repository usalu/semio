/** 🧍️ Real-time pose sampler of staffage figures: every clip is baked once into a table of world matrices at a fixed rate, then sampled per frame by interpolation without allocating.
 *
 * Bake (asynchronous, with progress and an `AbortSignal`): the staffage asset becomes a neutral model (`figureDocumentOf`), is tessellated by the kernel and prepared as a viewer {@link Scene}; each clip is posed by the kernel at `hz` samples per second. A row of a table is one 4x4 column-major matrix: first one per rigid node that carries geometry, then one skinning palette matrix `world(joint) * inverseBind` per joint.
 * Root travel of the clip is removed by default (`in-place`): the choreographer owns where a figure stands, the clip only moves the body.
 * Sample (per frame, per figure, allocation-free): two interpolated clips (a crossfade) blended and multiplied by the placement matrix straight into the stage's matrix slots and palette rows. Interpolating the baked matrices linearly leaves a chord error of at most `a dt^2 / 8` (`a` the bone's acceleration, `dt` the sample step): below 6 mm for the hand of a dribble at 60 Hz, below 1 mm at 240 Hz; the rate is the `hz` option.
 * Caches: one model per (asset, scale, style, clip set), one baked table per (model, clip, rate, root motion).
 *
 * Frames. Staffage is right-handed with `+Y` up, `+Z` ahead and `+X` left of the figure. The volleyball frame (see `../../🧬️schema/🎬️timeline/🟦️.ts`) has `x` ahead at yaw 0, `y` up and `z` to the right. {@link placementInto} is the one transform between them: staffage `(X, Y, Z)` maps to volleyball `(-z, y, x)` at yaw 0, then turns by the yaw about `y` and moves to the position.
 *
 * @see ./🔌️staffage/🟦️.ts — the only door into the staffage archive
 * @see ../../🧪️tests/🧍️figure-sampler/🟦️.ts — correctness and benchmark */
import { CancelledError, invert4, multiply4, poseModel, tessellate, type ModelDocument, type Operation } from "@semio-tech/framework-3d-js/model";
import { sceneOfAsync, type Scene } from "@semio-tech/framework-3d-js/model/viewer";
import { courtTravel } from "./🏃️travel/🟦️.ts";
import { FIGURE_BAKE_HZ, compileFigure, requestOf, type CompiledFigure } from "./🏗️compile/🟦️.ts";
export { compileFigure, type CompiledFigure } from "./🏗️compile/🟦️.ts";
import type { Asset, StyleId, Styling } from "./🔌️staffage/🟦️.ts";

/** 🎛️ What to bake: the staffage `asset`, the preset denominator `scale` (default 200: the coarsest mesh that still reads as a person), the `style` (default realistic) and `styling` a style other than realistic needs, the `clips` to prepare (default every clip of the asset) and the `mirrored` clips to prepare as mirror images too (default none) and the named `poses` the document carries for {@link bakePose} (default none: the rest pose). */
export type FigureSource = { readonly asset: Asset; readonly scale?: number; readonly style?: StyleId; readonly styling?: Styling; readonly clips?: readonly string[] | "all"; readonly mirrored?: readonly string[] | "all"; readonly poses?: readonly string[] };
/** ⏳️ Progress (fraction 0..1 and a label) and cancellation of a bake. A cancelled bake rejects with the signal's reason. */
export type Control = { readonly signal?: AbortSignal; readonly onProgress?: (fraction: number, label: string) => void };
/** 🎞️ How a clip is baked: samples per second (default 60) and whether root travel is removed. */
export type BakeOptions = Control & { readonly hz?: number; readonly rootMotion?: "in-place" | "travel"; readonly mirror?: boolean };

/** 🔑️ The key of a clip (or its mirror image) in {@link FigureModel.clips}. */
export const clipKey = (id: string, mirror = false): string => (mirror ? `${id}~mirror` : id);

/** 🎞️ A baked clip: `frames` uniformly spaced samples over `durationS` (the last at `durationS`), `rows` matrices each. `travel` holds per frame the horizontal displacement of the pelvis from its place at t = 0 that an in-place bake removed: left (staffage X) and ahead (staffage Z), metres, already mirrored for a mirror image; all zero when travel is kept. */
export type BakedClip = { readonly id: string; readonly durationS: number; readonly loop: boolean; readonly mirror: boolean; readonly hz: number; readonly frames: number; readonly stepS: number; readonly rows: number; readonly table: Float32Array; readonly travel: Float32Array };

/** 🧵️ The staffage material behind a surface of a figure: its id, its titles and every further field the asset states (a colour among them). */
export type FigureMaterial = { readonly id: string; readonly title: { readonly en: string }; readonly [field: string]: unknown };

/** 🧩️ What a surface of a baked figure is made of: the asset material of its solids, the grey tone the realistic style paints it with and its bone. */
export type FigureSurface = { readonly material: FigureMaterial; readonly tone: number; readonly bone: string };

/** 🧍️ A prepared figure: the viewer scene of its geometry, how its primitives read the baked rows, and the baked clips. */
export type FigureModel = {
  readonly key: string;
  readonly assetId: string;
  readonly scale: number;
  readonly scene: Scene;
  readonly document: ModelDocument;
  readonly heightM: number;
  readonly rigidNodes: Int32Array;
  readonly jointRows: number;
  readonly rows: number;
  readonly rowOfPrimitive: Int32Array;
  readonly skinned: Uint8Array;
  readonly materialTitles: readonly string[];
  readonly surfaceOf: readonly (FigureSurface | undefined)[];
  readonly clipIds: readonly string[];
  readonly rowIds: readonly string[];
  readonly clips: Map<string, BakedClip>;
  readonly pending: Map<string, Promise<BakedClip>>;
};

const MODELS = new Map<string, Promise<FigureModel>>();
const YIELD_MS = 12;

const reasonOf = (control: Control): unknown => control.signal?.reason ?? new DOMException("This operation was aborted", "AbortError");

const operationOf = (control: Control, from: number, to: number, label: string): Operation => ({
  report: (fraction) => control.onProgress?.(from + (to - from) * Math.max(0, Math.min(1, fraction)), label),
  cancelled: () => control.signal?.aborted === true,
});

async function guarded<T>(control: Control, work: () => Promise<T>): Promise<T> {
  try {
    return await work();
  } catch (error) {
    if (error instanceof CancelledError || control.signal?.aborted) throw reasonOf(control);
    throw error;
  }
}

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** 🏗️ Loads a figure from its staffage source and caches its prepared geometry and clips. */
export function loadFigure(source: FigureSource, control: Control = {}): Promise<FigureModel> {
  return cachedFigure(requestOf(source).key, () => compileFigure(source, { ...control, onProgress: (f, l) => control.onProgress?.(0.3 * f, l) }), control, 0.3);
}

/** 🎒️ Loads a compiled figure without re-evaluating the staffage rig. */
export function loadCompiledFigure(source: CompiledFigure, control: Control = {}): Promise<FigureModel> {
  return cachedFigure(source.key, () => Promise.resolve(source), control, 0);
}

function cachedFigure(key: string, compile: () => Promise<CompiledFigure>, control: Control, from: number): Promise<FigureModel> {
  const hit = MODELS.get(key);
  if (hit) return hit;
  const made = guarded(control, async () => {
    const source = await compile();
    const clips = source.document.animations.map((c) => c.id);
    const tess = await tessellate(source.document, source.quality, operationOf(control, from, 0.6, "tessellate"));
    const scene = await sceneOfAsync(tess, operationOf(control, 0.6, 0.7, "scene"));
    const rigid = new Map<number, number>();
    for (const p of scene.primitives) if (p.skin < 0 && !rigid.has(p.nodeIndex)) rigid.set(p.nodeIndex, rigid.size);
    const rowOfPrimitive = Int32Array.from(scene.primitives, (p) => (p.skin >= 0 ? rigid.size + scene.skins[p.skin]!.paletteOffset : rigid.get(p.nodeIndex)!));
    const rowIds: string[] = new Array<string>(rigid.size + scene.jointCount).fill("");
    for (const [node, row] of rigid) rowIds[row] = scene.nodeIds[node]!;
    for (const skin of scene.skins) skin.jointNodes.forEach((node, j) => { rowIds[rigid.size + skin.paletteOffset + j] = scene.nodeIds[node]!; });
    const surfaceOf = scene.materials.map((m) => source.surfaces[m.id]);
    const model: FigureModel = {
      key, assetId: source.assetId, scale: source.scale, scene, document: tess, heightM: source.heightM, rigidNodes: Int32Array.from(rigid.keys()), jointRows: scene.jointCount, rows: rigid.size + scene.jointCount, rowOfPrimitive,
      skinned: Uint8Array.from(scene.primitives, (p) => (p.skin >= 0 ? 1 : 0)), materialTitles: tess.materials.map((m) => m.title.en), surfaceOf, clipIds: clips, rowIds, clips: new Map(), pending: new Map(),
    };
    const mirrored = source.mirrored;
    const total = clips.length + mirrored.length;
    let done = 0;
    for (const clip of clips) {
      const base = done++;
      await bakeClip(model, clip, { ...control, onProgress: (f, l) => control.onProgress?.(0.7 + 0.3 * ((base + f) / total), l) });
    }
    for (const clip of mirrored) {
      const base = done++;
      await bakeClip(model, clip, { ...control, mirror: true, onProgress: (f, l) => control.onProgress?.(0.7 + 0.3 * ((base + f) / total), l) });
    }
    return model;
  });
  MODELS.set(key, made);
  made.catch(() => MODELS.delete(key));
  return made;
}

/** 🧹️ Forgets every prepared figure. */
export const clearFigureCache = (): void => MODELS.clear();

const PELVIS = "pelvis";

/** 🪞️ For every row the partner whose motion a mirror image takes over (the node with the suffix `-l` and `-r` swapped, or the row itself on the midline or without a partner) and the constant matrix `A = rest(partner)^-1 S rest(row)` that carries the partner's bone frame to this row's frame: bone frames of the two sides are not mirror images of each other, the geometry inside them is. */
interface Mirroring {
  readonly partner: Int32Array;
  readonly calibration: Float64Array;
}

const MIRRORINGS = new WeakMap<FigureModel, Mirroring>();
const MIRROR_X = [-1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

const mirroringOf = (model: FigureModel): Mirroring => {
  const hit = MIRRORINGS.get(model);
  if (hit) return hit;
  const index = new Map(model.rowIds.map((id, row) => [id, row]));
  const partner = Int32Array.from(model.rowIds, (id, row) => index.get(id.endsWith("-l") ? `${id.slice(0, -2)}-r` : id.endsWith("-r") ? `${id.slice(0, -2)}-l` : id) ?? row);
  const rest = bakePose(model, null).table, calibration = new Float64Array(model.rows * 16);
  for (let r = 0; r < model.rows; r++) {
    const own = Array.from(rest.subarray(r * 16, r * 16 + 16)), theirs = Array.from(rest.subarray(partner[r]! * 16, partner[r]! * 16 + 16));
    calibration.set(multiply4(invert4(theirs), multiply4(MIRROR_X, own)), r * 16);
  }
  const made = { partner, calibration };
  MIRRORINGS.set(model, made);
  return made;
};

/** 🪞️ The mirror image of a baked clip: every row becomes `S row_partner A` (`S` mirrors the figure's left, `A` as in {@link Mirroring}), the lateral travel is negated. It costs no kernel pose, and the figure at rest is its own mirror image. */
export function mirrorClip(model: FigureModel, source: BakedClip): BakedClip {
  const { partner, calibration } = mirroringOf(model), rows = model.rows, table = new Float32Array(source.table.length), travel = new Float32Array(source.travel.length);
  const A: number[][] = Array.from({ length: rows }, (_, r) => Array.from(calibration.subarray(r * 16, r * 16 + 16)));
  const flipped = new Array<number>(16);
  for (let f = 0; f < source.frames; f++) {
    for (let r = 0; r < rows; r++) {
      const from = (f * rows + partner[r]!) * 16;
      for (let i = 0; i < 16; i++) flipped[i] = (i & 3) === 0 ? -source.table[from + i]! : source.table[from + i]!;
      table.set(multiply4(flipped, A[r]!), (f * rows + r) * 16);
    }
    travel[f * 2] = -source.travel[f * 2]!;
    travel[f * 2 + 1] = source.travel[f * 2 + 1]!;
  }
  return { ...source, mirror: !source.mirror, table, travel };
}

type Posed = ReturnType<typeof poseModel>;

const writeRows = (model: FigureModel, posed: Posed, table: Float32Array, base: number): void => {
  for (let r = 0; r < model.rigidNodes.length; r++) table.set(posed.world[model.scene.nodeIds[model.rigidNodes[r]!]!]!, base + r * 16);
  for (const skin of model.scene.skins) {
    const sk = model.document.skins.find((x) => x.id === skin.id)!;
    for (let j = 0; j < skin.jointNodes.length; j++) {
      const m = multiply4(posed.world[model.scene.nodeIds[skin.jointNodes[j]!]!]!, sk.inverseBind[j] as unknown as number[]);
      table.set(m, base + (model.rigidNodes.length + skin.paletteOffset + j) * 16);
    }
  }
};

const travelNode = (model: FigureModel): string => (model.document.nodes.some((n) => n.id === PELVIS) ? PELVIS : model.document.nodes.find((n) => n.parent === null)!.id);

/** 🎞️ Bakes (once per model, clip, rate, root motion and mirroring) `clip` of `model` at `hz` (default 60) samples per second, yielding to the event loop every ~12 ms, reporting progress and honouring the signal. The default `in-place` bake removes the horizontal court path reported in `travel`. The rows retain local pelvis motion during foot loading. Combining them with the court path restores the original world pose. The `travel` mode keeps all translation in the rows. `mirror` bakes the mirror image (left and right swapped, lateral travel negated) of the same performance; it derives from the unmirrored table and costs no kernel poses. Default bakes land in `model.clips` under {@link clipKey}. */
export function bakeClip(model: FigureModel, clip: string, options: BakeOptions = {}): Promise<BakedClip> {
  const hz = options.hz ?? FIGURE_BAKE_HZ, rootMotion = options.rootMotion ?? "in-place", mirror = options.mirror ?? false;
  const key = `${clip}|${hz}|${rootMotion}|${mirror}`;
  const hit = model.pending.get(key);
  if (hit) return hit;
  const made = guarded(options, async () => {
    if (mirror) {
      const baked = mirrorClip(model, await bakeClip(model, clip, { ...options, mirror: false }));
      if (rootMotion === "in-place" && !model.clips.has(clipKey(clip, true))) model.clips.set(clipKey(clip, true), baked);
      return baked;
    }
    const animation = model.document.animations.find((a) => a.id === clip);
    if (!animation) throw new Error(`figure ${model.assetId}: unknown clip ${clip}`);
    const frames = Math.max(2, Math.ceil(animation.durationS * hz) + 1), step = animation.durationS / (frames - 1), rows = model.rows, table = new Float32Array(frames * rows * 16), travel = new Float32Array(frames * 2);
    const node = travelNode(model);
    let clock = Date.now(), x0 = 0, z0 = 0;
    for (let f = 0; f < frames; f++) {
      if (options.signal?.aborted) throw reasonOf(options);
      const posed = poseModel(model.document, { animation: clip, timeS: Math.min(f * step, animation.durationS) });
      const base = f * rows * 16, w = posed.world[node]!;
      if (f === 0) { x0 = w[12]!; z0 = w[14]!; }
      const dx = rootMotion === "in-place" ? w[12]! - x0 : 0, dz = rootMotion === "in-place" ? w[14]! - z0 : 0;
      writeRows(model, posed, table, base);
      travel[f * 2] = dx;
      travel[f * 2 + 1] = dz;
      options.onProgress?.((f + 1) / frames, clip);
      if (Date.now() - clock > YIELD_MS) {
        await tick();
        clock = Date.now();
      }
    }
    if (rootMotion === "in-place") {
      for (let axis = 0; axis < 2; axis++) {
        const input = Float64Array.from({ length: frames }, (_, f) => travel[2 * f + axis]!);
        const path = animation.loop ? input : courtTravel(input, step);
        for (let f = 0; f < frames; f++) {
          travel[2 * f + axis] = path[f]!;
          for (let r = 0; r < rows; r++) {
            const index = (f * rows + r) * 16 + 12 + 2 * axis;
            table[index] = table[index]! - path[f]!;
          }
        }
      }
    }
    const baked: BakedClip = { id: clip, durationS: animation.durationS, loop: animation.loop, mirror: false, hz, frames, stepS: step, rows, table, travel };
    if (rootMotion === "in-place" && !model.clips.has(clip)) model.clips.set(clip, baked);
    return baked;
  });
  model.pending.set(key, made);
  made.catch(() => model.pending.delete(key));
  return made;
}

/** 🗿️ The static pose `pose` (a pose id of the document, or the rest pose for `null`) as a baked clip of two identical frames, stored in `model.clips` as `pose:<id>` (`pose:rest`): props such as a court or a net are drawn through {@link poseFigure} like everything else. */
export function bakePose(model: FigureModel, pose: string | null): BakedClip {
  const id = `pose:${pose ?? "rest"}`, hit = model.clips.get(id);
  if (hit) return hit;
  const rows = model.rows, table = new Float32Array(2 * rows * 16);
  writeRows(model, poseModel(model.document, pose), table, 0);
  table.copyWithin(rows * 16, 0, rows * 16);
  const baked: BakedClip = { id, durationS: 1, loop: false, mirror: false, hz: 1, frames: 2, stepS: 1, rows, table, travel: new Float32Array(4) };
  model.clips.set(id, baked);
  return baked;
}

/** 🧭️ The clip `clip` of a model whose static pose `from` is replaced by `to` (both from {@link bakePose}): every row is moved by the difference of the two poses. Exact for joints the clip does not animate, e.g. a lowered net that still rings out when hit. */
export function retargetClip(clip: BakedClip, from: BakedClip, to: BakedClip): BakedClip {
  const rows = clip.rows, table = Float32Array.from(clip.table);
  for (let f = 0; f < clip.frames; f++) for (let r = 0; r < rows; r++) for (const k of [12, 13, 14]) table[(f * rows + r) * 16 + k] = table[(f * rows + r) * 16 + k]! + to.table[r * 16 + k]! - from.table[r * 16 + k]!;
  return { ...clip, table };
}

/** 🌀️ Writes the placement of a rigid body that spins about its own centre (a ball): the staffage frame of the model (`(X, Y, Z)` becomes `(-z, y, x)` of the volleyball frame, yaw 0) turned by the unit quaternion `q` (x, y, z, w of the volleyball frame, e.g. the integrated angular velocity), uniformly scaled by `scale`, so that the model's centre at `(0, centreY, 0)` of its own frame lands on `(x, y, z)`. Multiplying the baked rest rows by it equals posing the `spin` bone of the ball asset. */
export function spinPlacementInto(out: Float32Array | number[], offset: number, x: number, y: number, z: number, q: ArrayLike<number>, scale: number, centreY: number): void {
  const qx = q[0]!, qy = q[1]!, qz = q[2]!, qw = q[3]!;
  const r00 = 1 - 2 * (qy * qy + qz * qz), r01 = 2 * (qx * qy - qz * qw), r02 = 2 * (qx * qz + qy * qw);
  const r10 = 2 * (qx * qy + qz * qw), r11 = 1 - 2 * (qx * qx + qz * qz), r12 = 2 * (qy * qz - qx * qw);
  const r20 = 2 * (qx * qz - qy * qw), r21 = 2 * (qy * qz + qx * qw), r22 = 1 - 2 * (qx * qx + qy * qy);
  const ax = [0, 0, -1], ay = [0, 1, 0], az = [1, 0, 0];
  const col = (b: number[]): [number, number, number] => [(r00 * b[0]! + r01 * b[1]! + r02 * b[2]!) * scale, (r10 * b[0]! + r11 * b[1]! + r12 * b[2]!) * scale, (r20 * b[0]! + r21 * b[1]! + r22 * b[2]!) * scale];
  const cx = col(ax), cy = col(ay), cz = col(az);
  out[offset] = cx[0]; out[offset + 1] = cx[1]; out[offset + 2] = cx[2]; out[offset + 3] = 0;
  out[offset + 4] = cy[0]; out[offset + 5] = cy[1]; out[offset + 6] = cy[2]; out[offset + 7] = 0;
  out[offset + 8] = cz[0]; out[offset + 9] = cz[1]; out[offset + 10] = cz[2]; out[offset + 11] = 0;
  out[offset + 12] = x - cy[0] * centreY; out[offset + 13] = y - cy[1] * centreY; out[offset + 14] = z - cy[2] * centreY; out[offset + 15] = 1;
}

/** 🧭️ Writes the placement matrix (column-major) of a figure standing at `(x, y, z)` of the volleyball frame facing `yawRad` (0 faces +x, positive turns towards +z), uniformly scaled by `scale`, into `out` from `offset`: staffage `(X, Y, Z)` becomes `(s, 0, -c)`, `(0, 1, 0)`, `(c, 0, s)` for `(sin yaw, cos yaw)`. */
export function placementInto(out: Float32Array | number[], offset: number, x: number, y: number, z: number, yawRad: number, scale = 1): void {
  const c = Math.cos(yawRad) * scale, s = Math.sin(yawRad) * scale;
  out[offset] = s; out[offset + 1] = 0; out[offset + 2] = -c; out[offset + 3] = 0;
  out[offset + 4] = 0; out[offset + 5] = scale; out[offset + 6] = 0; out[offset + 7] = 0;
  out[offset + 8] = c; out[offset + 9] = 0; out[offset + 10] = s; out[offset + 11] = 0;
  out[offset + 12] = x; out[offset + 13] = y; out[offset + 14] = z; out[offset + 15] = 1;
}

const frameOf = (clip: BakedClip, timeS: number): number => {
  const d = clip.durationS;
  const t = clip.loop ? (d > 0 ? timeS - Math.floor(timeS / d) * d : 0) : Math.max(0, Math.min(timeS, d));
  return Math.min(t / clip.stepS, clip.frames - 1);
};

const tmp = new Float32Array(16);

/** 🏃️ Poses one figure instance without allocating: clip `a` at `ta`, optionally crossfaded with clip `b` at `tb` (`wb` is the weight of `b`, 0..1), each interpolated between baked frames, multiplied by `place` (16 column-major floats at `placeOffset`) and written to `matrices` (rigid rows from `matrixBase`, 16 floats each, contiguous) and `palette` (joint rows from `paletteRow`). The clips must be baked ({@link bakeClip}) from the same model. */
export function poseFigure(model: FigureModel, a: BakedClip, ta: number, b: BakedClip | null, tb: number, wb: number, place: ArrayLike<number>, placeOffset: number, matrices: Float32Array, matrixBase: number, palette: Float32Array, paletteRow: number): void {
  const rows = model.rows, rigid = model.rigidNodes.length;
  const fa = frameOf(a, ta), ia = Math.min(Math.floor(fa), a.frames - 2), ua = fa - ia, oa = ia * rows * 16, ob2 = oa + rows * 16;
  const blend = b !== null && wb > 0;
  let ib = 0, ub = 0, obA = 0, obB = 0;
  if (blend) {
    const fb = frameOf(b, tb);
    ib = Math.min(Math.floor(fb), b.frames - 2);
    ub = fb - ib;
    obA = ib * rows * 16;
    obB = obA + rows * 16;
  }
  const ta0 = a.table, tb0 = b?.table;
  for (let r = 0; r < rows; r++) {
    const ro = r * 16;
    for (let k = 0; k < 16; k++) {
      const va = ta0[oa + ro + k]! + (ta0[ob2 + ro + k]! - ta0[oa + ro + k]!) * ua;
      tmp[k] = blend ? va * (1 - wb) + (tb0![obA + ro + k]! + (tb0![obB + ro + k]! - tb0![obA + ro + k]!) * ub) * wb : va;
    }
    const out = r < rigid ? matrices : palette, o = r < rigid ? matrixBase + r * 16 : (paletteRow + r - rigid) * 16;
    for (let c = 0; c < 4; c++) for (let q = 0; q < 4; q++) {
      out[o + c * 4 + q] = place[placeOffset + q]! * tmp[c * 4]! + place[placeOffset + 4 + q]! * tmp[c * 4 + 1]! + place[placeOffset + 8 + q]! * tmp[c * 4 + 2]! + place[placeOffset + 12 + q]! * tmp[c * 4 + 3]!;
    }
  }
}
