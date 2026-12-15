/** 🧊️ The 3D scene of the volleyball site on the framework renderer (`@semio-tech/framework-3d-js/model/viewer`): the handcrafted court, net system and ball of the staffage catalog, twelve posed players, shadows and the tactical overlays, drawn from a {@link Snapshot}.
 *
 * One library scene is uploaded once (the procedural overlays, the baked {@link FigureModel}s of the players and of the props merged by `mergeScenes`); every frame the {@link Stage} lists the instances: players pose by interpolating baked clip tables (`poseFigure`), the court, the net and the ball are posed the same way from their own baked rows, ribbons and trails update their vertices in place (`updateVertices`), nothing is reloaded and nothing is allocated on the hot path.
 * Two layers: {@link Scene3dRenderer} is pure drawing on any `RenderBackend` (testable headlessly on the software backend); {@link createScene3d} adds the canvas: WebGL2 with software fallback, resize with a capped device pixel ratio, pause when hidden or off screen, reduced motion, pointer, touch and keyboard orbit control.
 *
 * Frame: volleyball metres (`x` to the opponent, `y` up, `z` right); figures and props are placed by `placementInto` of `../🧍️figures/🟦️.ts` (the court and the net at the origin, yaw 0: the asset's `x` along the court is the scene's `x`). Home players wear blue, away players red-orange; the selected player stands in a gold ring, related players in a thin one; the target marker, path arrows and the ball preview lie on the floor.
 * Props: the net hangs at the height of its `net-height` joint through the poses `men-2-43` and `women-2-24` ({@link Scene3dRendererOptions.net}); when the ball crosses the net plane inside the mesh between two snapshots the asset clip `ball-into-net` plays (state kept between snapshots, reset on a seek) and a beach net ripples in `wind-ripple`; the ball asset of the discipline is placed with its centre on the ball position and turned by the integrated angular velocity, which is posing its `spin` bone.
 *
 * @see ../../🧬️schema/🎬️timeline/🟦️.ts
 * @see ../🎥️camera/🟦️.ts */
import { MATERIAL_STRIDE, SoftwareBackend, Stage, createWebGl2Backend, mergeScenes, sceneOfGeometry, type GeometryItem, type RenderBackend, type RenderStyle, type SceneMaterial } from "@semio-tech/framework-3d-js/model/viewer";
import type { Discipline, Snapshot } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import { NET_HEIGHT_M, type NetHeight } from "../../🧬️schema/🎬️match/🟦️.ts";
import { COURTS, courtSpecOf, createCameraRig, orbitFromPose, orbitKey, orbitPan, orbitRotate, orbitZoom, projectionMatrix, setRig, updateCamera, viewMatrix, type CameraPose, type CameraRig, type CourtSpec, type RigKind } from "../🎥️camera/🟦️.ts";
import { bakePose, clipKey, placementInto, poseFigure, retargetClip, spinPlacementInto, type BakedClip, type FigureModel, type FigureSource } from "../🧍️figures/🟦️.ts";
import type { Asset } from "../🧍️figures/🔌️staffage/🟦️.ts";
import { RIBBON_POINTS, blobGeometry, crispBlobGeometry, crossGeometry, discGeometry, linear, ribbonItem, ringGeometry, writeRibbon } from "./🧱️geometry/🟦️.ts";
import { HIGH_CONTRAST, LIGHTING, beachGeometry, hallGeometry, type Lighting } from "./🏟️environment/🟦️.ts";
import { TEAM_COLOURS, paintOf, shade, teamRoleOf } from "./🎨️palette/🟦️.ts";

/** 🎽️ Which materials of a figure take the team colour: by their English title. */
export type TeamMaterial = (title: string, materialId?: string) => boolean;

/** 🏟️ The staffage assets of the props and how they are prepared: catalog id, preset scale and the poses and clips the renderer plays. */
export const PROPS = {
  court: { indoor: { id: "volleyball-court", scale: 100 }, beach: { id: "beach-volleyball-court", scale: 200 } },
  net: { id: "volleyball-net-system", scale: 100, poses: ["men-2-43", "women-2-24"], clips: ["ball-into-net", "wind-ripple"] },
  ball: { indoor: { id: "volleyball", scale: 100 }, beach: { id: "beach-volleyball", scale: 100 } },
} as const;

/** 🏟️ The catalog ids of every prop asset of {@link PROPS}. */
export const PROP_ASSET_IDS: readonly string[] = [PROPS.court.indoor.id, PROPS.court.beach.id, PROPS.net.id, PROPS.ball.indoor.id, PROPS.ball.beach.id];

/** 🏟️ The prepared prop models the renderer draws. */
export interface Scene3dProps {
  readonly court: Readonly<Record<Discipline, FigureModel>>;
  readonly net: FigureModel;
  readonly ball: Readonly<Record<Discipline, FigureModel>>;
}

/** 🏟️ The {@link FigureSource} of a prop asset: its scale, poses and clips as the renderer plays them (`assets` are the catalog assets by id). */
export const propSources = (assets: ReadonlyMap<string, Asset>): { readonly court: Readonly<Record<Discipline, FigureSource>>; readonly net: FigureSource; readonly ball: Readonly<Record<Discipline, FigureSource>> } => {
  const pick = (id: string): Asset => {
    const asset = assets.get(id);
    if (!asset) throw new Error(`scene3d: missing prop asset ${id}`);
    return asset;
  };
  return {
    court: { indoor: { asset: pick(PROPS.court.indoor.id), scale: PROPS.court.indoor.scale, clips: [] }, beach: { asset: pick(PROPS.court.beach.id), scale: PROPS.court.beach.scale, clips: [] } },
    net: { asset: pick(PROPS.net.id), scale: PROPS.net.scale, clips: [...PROPS.net.clips], poses: [...PROPS.net.poses] },
    ball: { indoor: { asset: pick(PROPS.ball.indoor.id), scale: PROPS.ball.indoor.scale, clips: [] }, beach: { asset: pick(PROPS.ball.beach.id), scale: PROPS.ball.beach.scale, clips: [] } },
  };
};

/** 👁️ How the scene looks, changeable between frames without rebuilding anything: the `environment` (hall or beach around the court), `highContrast` (no environment, black backdrop, bolder ball outline), the ball `trail` of fading dots, the least apparent `ballMinPx` radius of the ball in CSS pixels (the ball is drawn larger than its true size when it would be smaller), `calm` (reduced motion: the beach net does not ripple) and the `viewportPx` height of the picture the apparent size is measured against. */
export interface Look {
  environment: boolean;
  highContrast: boolean;
  trail: boolean;
  ballMinPx: number;
  calm: boolean;
  viewportPx: number;
}

/** 👁️ The look the scene starts with. */
export const DEFAULT_LOOK: Readonly<Look> = { environment: true, highContrast: false, trail: true, ballMinPx: 7, calm: false, viewportPx: 600 };

/** ⚙️ What the renderer needs: the baked player figures per discipline (a missing discipline falls back to the other), the baked props, the category whose net height the match is played at (`men` 2.43 m or `women` 2.24 m; the setup states it, there is no default), the `look` and the team material rule (`(title, materialId)`; by default the jersey of the asset, else the English title of the surface). */
export interface Scene3dRendererOptions {
  readonly figures: Readonly<Partial<Record<Discipline, FigureModel>>>;
  readonly props: Scene3dProps;
  readonly net: NetHeight;
  readonly look?: Partial<Look>;
  readonly teamMaterial?: TeamMaterial;
  readonly maxFigures?: number;
}

const POOL = 10, LINE_POINTS = 64, LINE_VERTS = LINE_POINTS, TRAIL_DOTS = 14;
const NET_POSES = { men: "men-2-43", women: "women-2-24" } as const;
const IMPACT_CLIP = "ball-into-net";
const RIPPLE_CLIP = "wind-ripple";
const IMPACT_RANGE_M = 1.0;

const mat = (id: string, base: readonly [number, number, number, number], o: Partial<SceneMaterial> = {}): SceneMaterial => ({ id, baseColor: base, emissive: [0, 0, 0], metallic: 0, roughness: 0.8, unlit: false, doubleSided: false, blend: false, ...o });

const lineStrip = (id: string, material: number): GeometryItem => {
  const indices: number[] = [];
  for (let k = 0; k < LINE_POINTS - 1; k++) indices.push(k, k + 1);
  return { id, mode: "lines", positions: [], normals: new Array<number>(LINE_VERTS * 3).fill(0), colors: new Array<number>(LINE_VERTS * 4).fill(1), indices, material, capacityVertices: LINE_VERTS, capacityIndices: indices.length };
};

const trs = (m: Float32Array, o: number, x: number, y: number, z: number, sx: number, sy: number, sz: number, yaw = 0): void => {
  const c = Math.cos(yaw), s = Math.sin(yaw);
  m[o] = c * sx; m[o + 1] = 0; m[o + 2] = s * sx; m[o + 3] = 0;
  m[o + 4] = 0; m[o + 5] = sy; m[o + 6] = 0; m[o + 7] = 0;
  m[o + 8] = -s * sz; m[o + 9] = 0; m[o + 10] = c * sz; m[o + 11] = 0;
  m[o + 12] = x; m[o + 13] = y; m[o + 14] = z; m[o + 15] = 1;
};

/** 🧊️ A model in the merged library: where its primitives and materials start. */
interface Part {
  readonly model: FigureModel;
  readonly primitive: number;
  readonly material: number;
}

/** 🎽️ A player model with its team tints and a clip to fall back to. */
interface Player extends Part {
  readonly tint: Record<"home" | "away", Int32Array>;
  readonly fallback: BakedClip;
}

/** 🏟️ The props of one discipline. */
interface Stagecraft {
  readonly court: Part;
  readonly ball: Part;
  readonly rest: BakedClip;
  readonly radiusM: number;
}

/** 🖌️ Draws snapshots with a {@link Stage} on a render backend. */
export class Scene3dRenderer {
  readonly stage: Stage;
  readonly backend: RenderBackend;
  readonly look: Look;
  drawCalls = 0;
  missingClips = 0;
  private readonly parts = new Map<FigureModel, Part>();
  private readonly figures: Partial<Record<Discipline, Player>> = {};
  private readonly props: Record<Discipline, Stagecraft>;
  private readonly net: { readonly part: Part; readonly rest: BakedClip; readonly impact: BakedClip; readonly ripple: BakedClip; readonly topM: number };
  private readonly P: Record<string, number> = {};
  private readonly M: Record<string, number> = {};
  private readonly place = new Float32Array(16);
  private readonly xs = new Float64Array(RIBBON_POINTS);
  private readonly zs = new Float64Array(RIBBON_POINTS);
  private readonly dynamic: { start: number; end: number };
  private readonly styles: Record<"indoor" | "beach" | "contrast", RenderStyle>;
  private lastBall: [number, number, number] | null = null;
  private lastTime = Number.NaN;
  private impact = { ageS: 99, side: 1 };
  private readonly maxFigures: number;

  constructor(backend: RenderBackend, options: Scene3dRendererOptions) {
    this.backend = backend;
    this.maxFigures = options.maxFigures ?? 16;
    this.look = { ...DEFAULT_LOOK, ...options.look };
    this.styles = { indoor: { background: LIGHTING.indoor.background }, beach: { background: LIGHTING.beach.background }, contrast: { background: HIGH_CONTRAST.background } };
    const items: GeometryItem[] = [], materials: SceneMaterial[] = [];
    const m = (name: string, material: SceneMaterial): number => { this.M[name] = materials.length; materials.push(material); return materials.length - 1; };
    const add = (name: string, item: GeometryItem): number => { this.P[name] = items.length; items.push(item); return items.length - 1; };
    const unlit = { unlit: true, roughness: 1 };
    m("shadow", mat("shadow", [0, 0, 0, 0.42], { unlit: true, blend: true, doubleSided: true }));
    m("shadow-crisp", mat("shadow-crisp", [0, 0, 0, 0.5], { unlit: true, blend: true, doubleSided: true }));
    m("hall", mat("hall", [1, 1, 1, 1], { roughness: 0.92 }));
    m("hall-lamp", mat("hall-lamp", [1, 1, 1, 1], { unlit: true, emissive: [0.15, 0.14, 0.1] }));
    m("terrain", mat("terrain", [1, 1, 1, 1], { roughness: 0.97 }));
    m("sky", mat("sky", [1, 1, 1, 1], { unlit: true, doubleSided: true }));
    m("halo-dark", mat("halo-dark", linear("#0b1220"), { unlit: true, doubleSided: true }));
    m("halo-light", mat("halo-light", linear("#ffffff"), { unlit: true, doubleSided: true }));
    m("trail-dot", mat("trail-dot", [1, 1, 1, 0.55], { unlit: true, blend: true, doubleSided: true }));
    m("ball-shadow", mat("ball-shadow", [0, 0, 0, 0.4], { unlit: true, blend: true, doubleSided: true }));
    m("ring-selected", mat("ring-selected", linear("#f5b301"), { unlit: true, doubleSided: true }));
    m("ring-related", mat("ring-related", linear("#38bdf8"), { unlit: true, doubleSided: true }));
    m("marker-target", mat("marker-target", linear("#ff8a00"), { unlit: true, doubleSided: true }));
    m("marker-landing", mat("marker-landing", linear("#ef4444"), { unlit: true, doubleSided: true }));
    m("marker-note", mat("marker-note", linear("#94a3b8"), { unlit: true, doubleSided: true }));
    m("arrow-move", mat("arrow-move", linear("#10b981"), { unlit: true, doubleSided: true }));
    m("arrow-ball", mat("arrow-ball", linear("#8b5cf6"), { unlit: true, doubleSided: true }));
    m("guide-ok", mat("guide-ok", linear("#22c55e"), { unlit: true, doubleSided: true }));
    m("guide-fault", mat("guide-fault", linear("#ef4444"), { unlit: true, doubleSided: true }));
    m("guide-info", mat("guide-info", linear("#64748b"), { unlit: true, doubleSided: true }));
    m("trail", mat("trail", linear("#ffffff", 1), unlit));
    m("preview", mat("preview", linear("#8b5cf6"), unlit));
    add("blob", blobGeometry().item("blob", this.M["shadow"]!));
    add("blob-crisp", crispBlobGeometry().item("blob-crisp", this.M["shadow-crisp"]!));
    const hall = hallGeometry(), beach = beachGeometry();
    add("hall", hall.shell.item("hall", this.M["hall"]!));
    add("hall-lamps", hall.panels.item("hall-lamps", this.M["hall-lamp"]!));
    add("beach-ground", beach.ground.item("beach-ground", this.M["terrain"]!));
    add("beach-sky", beach.sky.item("beach-sky", this.M["sky"]!));
    add("ring", ringGeometry().item("ring", this.M["ring-selected"]!));
    add("cross", crossGeometry().item("cross", this.M["marker-landing"]!));
    add("disc", discGeometry().item("disc", this.M["marker-note"]!));
    for (let i = 0; i < POOL; i++) add(`move${i}`, ribbonItem(`move${i}`, this.M["arrow-move"]!));
    for (let i = 0; i < POOL; i++) add(`guide${i}`, ribbonItem(`guide${i}`, this.M["guide-ok"]!));
    for (let i = 0; i < 2; i++) add(`ballpath${i}`, ribbonItem(`ballpath${i}`, this.M["arrow-ball"]!));
    for (let i = 0; i < 2; i++) add(`preview${i}`, lineStrip(`preview${i}`, this.M["preview"]!));
    add("trail", lineStrip("trail", this.M["trail"]!));
    const stat = sceneOfGeometry(items, materials);

    const players = [...new Set([options.figures.indoor, options.figures.beach].filter((f): f is FigureModel => f !== undefined))];
    const pr = options.props;
    const propModels = [...new Set([pr.court.indoor, pr.court.beach, pr.net, pr.ball.indoor, pr.ball.beach])];
    const models = [...players, ...propModels];
    const merged = mergeScenes([stat, ...models.map((f) => f.scene)]);
    const partOf = (f: FigureModel): Part => {
      const off = merged.offsets[models.indexOf(f) + 1]!, part = { model: f, primitive: off.primitive, material: off.material };
      this.parts.set(f, part);
      return part;
    };
    const team = options.teamMaterial ?? ((t, id) => (id === undefined ? /jersey|shirt|uniform|trikot|torso|chest|thoracic|ribcage/i.test(t) : teamRoleOf({ id, title: { en: t } }) === "jersey"));
    const paintable = merged.scene.materials as SceneMaterial[];
    for (const f of models) {
      const off = merged.offsets[models.indexOf(f) + 1]!;
      f.surfaceOf.forEach((surface, i) => {
        const paint = surface ? paintOf(surface.material) : undefined;
        if (!surface || !paint) return;
        const old = paintable[off.material + i]!, [r, g, b] = linear(paint.hex);
        paintable[off.material + i] = { ...old, baseColor: [r, g, b, old.blend && paint.alpha !== undefined ? paint.alpha : old.baseColor[3]], roughness: paint.roughness ?? old.roughness, metallic: paint.metallic ?? old.metallic };
      });
    }
    const maxFigures = options.maxFigures ?? 16;
    let tintCursor = merged.scene.materials.length, extraRows = 0, extraMatrices = 0, extraDraws = 0;
    const tintSpecs: { from: number; to: number; team: "home" | "away"; shorts: boolean }[] = [];
    for (const f of players) {
      const part = partOf(f), tint = { home: new Int32Array(f.scene.materials.length).fill(-1), away: new Int32Array(f.scene.materials.length).fill(-1) };
      f.materialTitles.forEach((title, i) => {
        const surface = f.surfaceOf[i], role = surface ? teamRoleOf(surface.material) : undefined;
        const jersey = surface ? (role === "jersey" || (role === "shorts" && surface.tone > 0.6) || (options.teamMaterial !== undefined && team(title, surface.material.id))) : team(title);
        const shorts = !jersey && role === "shorts";
        if ((!jersey && !shorts) || i >= f.scene.materials.length) return;
        for (const t of ["home", "away"] as const) { tint[t][i] = tintCursor; tintSpecs.push({ from: part.material + i, to: tintCursor, team: t, shorts }); tintCursor++; }
      });
      const fallback = [...f.clips.values()][0];
      if (!fallback) throw new Error(`scene3d: figure ${f.assetId} has no baked clip`);
      for (const d of ["indoor", "beach"] as const) if (options.figures[d] === f) this.figures[d] = { ...part, tint, fallback };
      extraRows = Math.max(extraRows, f.jointRows);
      extraMatrices = Math.max(extraMatrices, f.rigidNodes.length);
      extraDraws = Math.max(extraDraws, f.scene.primitives.length);
    }
    for (const d of ["indoor", "beach"] as const) this.figures[d] ??= this.figures[d === "indoor" ? "beach" : "indoor"];
    const propRows = propModels.reduce((a, f) => a + f.jointRows, 0), propMatrices = propModels.reduce((a, f) => a + f.rigidNodes.length, 0), propDraws = propModels.reduce((a, f) => a + f.scene.primitives.length, 0);
    const mode = options.net, topM = NET_HEIGHT_M[mode];
    const menRest = bakePose(pr.net, NET_POSES.men), restNet = bakePose(pr.net, NET_POSES[mode]);
    const lower = (clip: string): BakedClip => {
      const baked = pr.net.clips.get(clip);
      if (!baked) throw new Error(`scene3d: the net asset has no baked clip ${clip}`);
      return mode === "men" ? baked : retargetClip(baked, menRest, restNet);
    };
    this.net = { part: partOf(pr.net), rest: restNet, impact: lower(IMPACT_CLIP), ripple: lower(RIPPLE_CLIP), topM };
    const stagecraft = (d: Discipline): Stagecraft => ({ court: partOf(pr.court[d]), ball: partOf(pr.ball[d]), rest: bakePose(pr.court[d], null), radiusM: pr.ball[d].heightM / 2 });
    this.props = { indoor: stagecraft("indoor"), beach: stagecraft("beach") };
    for (const d of ["indoor", "beach"] as const) bakePose(pr.ball[d], null);
    this.stage = new Stage(merged.scene, { maxDraws: maxFigures * (extraDraws + 3) + propDraws + 128, maxMatrices: maxFigures * (extraMatrices + 4) + propMatrices + 96, paletteRows: maxFigures * Math.max(extraRows, 1) + propRows, maxMaterials: tintCursor + 4 });
    for (const t of tintSpecs) this.stage.tint(t.from, t.to, ...linear(t.shorts ? shade(TEAM_COLOURS[t.team], 0.38) : TEAM_COLOURS[t.team]).slice(0, 3) as [number, number, number]);
    const first = this.stage.scene.primitives[this.P[`move0`]!]!, lastP = this.stage.scene.primitives[this.P["trail"]!]!;
    this.dynamic = { start: first.vertexStart, end: lastP.vertexStart + lastP.vertexCount };
    backend.load(this.stage.scene);
  }

  /** 🧊️ Where the primitives and materials of a model start in the uploaded library (for inspection), or `undefined` for a model the renderer does not draw. */
  partOf(model: FigureModel): { readonly primitive: number; readonly material: number } | undefined {
    return this.parts.get(model);
  }

  /** 🥅️ Detects net contact between two snapshots. */
  private advance(snapshot: Snapshot, dtS: number): void {
    const p = snapshot.ball.position, court = COURTS[snapshot.discipline];
    if (this.lastBall && Math.abs(dtS) < 0.25 && snapshot.ball.visible) {
      const px = this.lastBall[0];
      if ((px < 0) !== (p.x < 0) && Math.abs(p.z) < court.widthM / 2 + 0.5) {
        const t = px / (px - p.x), y = this.lastBall[1] + (p.y - this.lastBall[1]) * t;
        if (y > this.net.topM - IMPACT_RANGE_M && y < this.net.topM - 0.02) this.impact = { ageS: 0, side: px < 0 ? 1 : -1 };
      }
    } else if (!Number.isFinite(dtS) || Math.abs(dtS) >= 0.25) this.impact.ageS = 99;
    this.lastBall = [p.x, p.y, p.z];
    if (this.impact.ageS < this.net.impact.durationS) this.impact.ageS += Math.max(dtS, 0);
  }

  /** 🧊️ Lists every instance of a baked model (placed by `place`) with the rows of `clipA` at `tA`, optionally crossfaded with `clipB`; `tint` picks the team materials of a player. */
  private draw(part: Part, clipA: BakedClip, tA: number, clipB: BakedClip | null, tB: number, wB: number, place: Float32Array, paletteRow: number, tint?: Int32Array): number {
    const st = this.stage, f = st.frame, model = part.model, prims = model.scene.primitives;
    const base = st.matrix(model.rigidNodes.length);
    poseFigure(model, clipA, tA, clipB, tB, wB, place, 0, f.matrices, base, f.palette, paletteRow);
    for (let i = 0; i < prims.length; i++) {
      const pr = prims[i]!, mi = tint ? tint[pr.materialIndex]! : -1, material = mi >= 0 ? mi : part.material + pr.materialIndex, id = part.primitive + i;
      if (model.skinned[i]) st.skinned(id, paletteRow + (model.rowOfPrimitive[i]! - model.rigidNodes.length), material);
      else st.rigid(id, base + model.rowOfPrimitive[i]! * 16, material);
    }
    return paletteRow + model.jointRows;
  }

  private ground(count: number, base: number, width: number, head: number, y: number): number {
    return writeRibbon(this.stage.scene.vertices, base, this.xs, this.zs, count, width, head, y);
  }

  private ribbon(pool: string, k: number, pts: readonly { readonly x: number; readonly z: number }[], width: number, head: number, material: number, y: number): void {
    const n = Math.min(pts.length, RIBBON_POINTS);
    for (let i = 0; i < n; i++) {
      const src = pts[n === pts.length ? i : Math.round((i * (pts.length - 1)) / (n - 1))]!;
      this.xs[i] = src.x;
      this.zs[i] = src.z;
    }
    const id = this.P[`${pool}${k}`]!, count = this.ground(n, this.stage.scene.primitives[id]!.vertexStart, width, head, y);
    if (count > 0) this.stage.rigid(id, this.stage.identity, material, count);
  }

  /** 🎞️ Draws `snapshot` through `pose` (a camera at `aspect`) after `dtS` seconds of snapshot time since the last call. */
  render(snapshot: Snapshot, pose: CameraPose, aspect: number, dtS: number): void {
    const st = this.stage, sc = st.scene, f = st.frame, d = snapshot.discipline, P = this.P, M = this.M, fig = this.figures[d], craft = this.props[d];
    if (Number.isNaN(this.lastTime)) dtS = 0;
    this.lastTime = snapshot.timeS;
    this.advance(snapshot, dtS);
    viewMatrix(pose, f.view);
    st.begin(f.view, projectionMatrix(pose, aspect, f.projection), pose.eye);
    const I = st.identity, mats = f.matrices, look = this.look, light: Lighting = look.highContrast ? HIGH_CONTRAST : LIGHTING[d];
    const place = this.place;
    f.light.direction.set(light.direction);
    f.light.color.set(light.colour);
    f.light.sky.set(light.sky);
    f.light.ground.set(light.ground);
    if (look.environment && !look.highContrast) {
      if (d === "indoor") { st.rigid(P["hall"]!, I, M["hall"]!); st.rigid(P["hall-lamps"]!, I, M["hall-lamp"]!); }
      else { st.rigid(P["beach-ground"]!, I, M["terrain"]!); st.rigid(P["beach-sky"]!, I, M["sky"]!); }
    }
    let paletteRow = 0;
    const ballShadowAlpha = Math.max(0.1, 0.45 - snapshot.ball.position.y * 0.05);
    f.materials[M["ball-shadow"]! * MATERIAL_STRIDE + 3] = ballShadowAlpha;
    const crisp = light.shadowCrisp, shadowPrim = crisp ? P["blob-crisp"]! : P["blob"]!, shadowMat = crisp ? M["shadow-crisp"]! : M["shadow"]!;
    f.materials[shadowMat * MATERIAL_STRIDE + 3] = light.shadowAlpha;
    const tilt = Math.hypot(light.direction[0], light.direction[2]) / light.direction[1], sunYaw = Math.atan2(-light.direction[2], -light.direction[0]);
    let figuresDrawn = 0;
    for (const p of snapshot.players) {
      if (++figuresDrawn > this.maxFigures) break;
      const lift = Math.max(p.position.y, 0), o = st.matrix(), r = 0.62 * (1 + lift * 0.15);
      if (crisp) trs(mats, o, p.position.x + Math.cos(sunYaw) * 0.5 * tilt, 0.004, p.position.z + Math.sin(sunYaw) * 0.5 * tilt, 0.42 + 0.5 * tilt, 1, 0.42, sunYaw);
      else trs(mats, o, p.position.x, 0.004, p.position.z, r, 1, r);
      st.rigid(shadowPrim, o, shadowMat);
      if (p.highlight !== "none") {
        const ro = st.matrix(), rr = p.highlight === "selected" ? 0.92 : 0.8;
        trs(mats, ro, p.position.x, 0.008, p.position.z, rr, 1, rr);
        st.rigid(P["ring"]!, ro, p.highlight === "selected" ? M["ring-selected"]! : M["ring-related"]!);
      }
      if (!fig) continue;
      const model = fig.model, key = clipKey(p.clip, p.mirror), clipA = model.clips.get(key) ?? fig.fallback, clipB = p.blend ? model.clips.get(clipKey(p.blend.clip, p.blend.mirror)) ?? null : null;
      if (!model.clips.has(key)) this.missingClips++;
      placementInto(place, 0, p.position.x, p.position.y, p.position.z, p.facingRad);
      paletteRow = this.draw(fig, clipA, p.clipTimeS, clipB, p.blend?.clipTimeS ?? 0, p.blend?.weight ?? 0, place, paletteRow, fig.tint[p.team]);
    }
    placementInto(place, 0, 0, 0, 0, 0);
    paletteRow = this.draw(craft.court, craft.court.model.clips.get("pose:rest")!, 0, null, 0, 0, place, paletteRow);
    const net = this.net, hit = this.impact.ageS < net.impact.durationS, wind = !hit && d === "beach" && !look.calm;
    if (hit) placementInto(place, 0, 0, 0, 0, this.impact.side > 0 ? 0 : Math.PI);
    paletteRow = this.draw(net.part, hit ? net.impact : wind ? net.ripple : net.rest, hit ? this.impact.ageS : snapshot.timeS, null, 0, 0, place, paletteRow);
    const bp = snapshot.ball.position, trueR = snapshot.ball.radiusM ?? craft.radiusM;
    if (snapshot.ball.visible) {
      const e = pose.eye, dist = Math.hypot(bp.x - e[0], bp.y - e[1], bp.z - e[2]), persp = 2 * dist * Math.tan(pose.fovY / 2), viewM = persp + (pose.orthoHeight - persp) * pose.orthoBlend;
      const shown = Math.min(Math.max(trueR, (look.ballMinPx * viewM) / Math.max(look.viewportPx, 1)), trueR * 3), br = shown / craft.radiusM;
      const sh = st.matrix(), s = (crisp ? 0.2 : 0.22) * (shown / trueR) * (1 + Math.max(bp.y, 0) * 0.08);
      trs(mats, sh, bp.x, 0.005, bp.z, s, 1, s);
      st.rigid(P["blob"]!, sh, M["ball-shadow"]!);
      const v = f.view, billboard = (x: number, y: number, z: number, radius: number): number => {
        const o = st.matrix();
        mats[o] = v[0]! * radius; mats[o + 1] = v[4]! * radius; mats[o + 2] = v[8]! * radius; mats[o + 3] = 0;
        mats[o + 4] = v[2]! * radius; mats[o + 5] = v[6]! * radius; mats[o + 6] = v[10]! * radius; mats[o + 7] = 0;
        mats[o + 8] = v[1]! * radius; mats[o + 9] = v[5]! * radius; mats[o + 10] = v[9]! * radius; mats[o + 11] = 0;
        mats[o + 12] = x; mats[o + 13] = y; mats[o + 14] = z; mats[o + 15] = 1;
        return o;
      };
      const behind = (k: number): [number, number, number] => [bp.x - v[2]! * shown * k, bp.y - v[6]! * shown * k, bp.z - v[10]! * shown * k], bold = look.highContrast ? 1.28 : 1;
      const lightHalo = behind(1.05), darkHalo = behind(1.025);
      st.rigid(P["disc"]!, billboard(lightHalo[0], lightHalo[1], lightHalo[2], shown * 1.5 * bold), M["halo-light"]!);
      st.rigid(P["disc"]!, billboard(darkHalo[0], darkHalo[1], darkHalo[2], shown * 1.3 * bold), M["halo-dark"]!);
      spinPlacementInto(place, 0, bp.x, bp.y, bp.z, snapshot.ball.orientation, br, craft.radiusM);
      this.draw(craft.ball, craft.ball.model.clips.get("pose:rest")!, 0, null, 0, 0, place, paletteRow);
      const tr = snapshot.ball.trail;
      if (look.trail && tr.length > 0) {
        const n = Math.min(tr.length, TRAIL_DOTS);
        for (let i = 0; i < n; i++) {
          const pt = tr[i]!, k = 1 - i / (n + 1);
          st.rigid(P["disc"]!, billboard(pt.x, pt.y, pt.z, shown * (0.25 + 0.5 * k)), M["trail-dot"]!);
        }
      }
    }
    let move = 0, guide = 0, ballArrow = 0, preview = 0;
    for (const a of snapshot.arrows) {
      if (a.points.length < 2) continue;
      if (a.kind === "ball") {
        if (ballArrow < 2) this.ribbon("ballpath", ballArrow++, a.points, 0.07, 0.35, M["arrow-ball"]!, 0.012);
        if (preview < 2) {
          const prim = sc.primitives[P[`preview${preview}`]!]!, n = Math.min(a.points.length, LINE_POINTS);
          for (let i = 0; i < n; i++) {
            const pt = a.points[n === a.points.length ? i : Math.round((i * (a.points.length - 1)) / (n - 1))]!, o = (prim.vertexStart + i) * 10;
            sc.vertices[o] = pt.x; sc.vertices[o + 1] = pt.y; sc.vertices[o + 2] = pt.z;
          }
          st.rigid(P[`preview${preview}`]!, I, M["preview"]!, 2 * (n - 1));
          preview++;
        }
      } else if (move < POOL) this.ribbon("move", move++, a.points, 0.16, 0.6, a.kind === "overlap" ? M["guide-fault"]! : M["arrow-move"]!, 0.011);
    }
    for (const g of snapshot.guides) if (guide < POOL) {
      this.xs[0] = g.from.x; this.zs[0] = g.from.z; this.xs[1] = g.to.x; this.zs[1] = g.to.z;
      const prim = sc.primitives[P[`guide${guide}`]!]!, count = this.ground(2, prim.vertexStart, 0.07, 0, 0.01);
      st.rigid(P[`guide${guide}`]!, I, g.status === "ok" ? M["guide-ok"]! : g.status === "fault" ? M["guide-fault"]! : M["guide-info"]!, count);
      guide++;
    }
    for (const mk of snapshot.markers) {
      const o = st.matrix(), kind = mk.kind;
      const r = kind === "target" ? 0.55 : kind === "serve-spot" ? 0.4 : kind === "landing" ? 0.35 : 0.14;
      trs(mats, o, mk.position.x, 0.009, mk.position.z, r, 1, r);
      if (kind === "target" || kind === "serve-spot") { st.rigid(P["ring"]!, o, M["marker-target"]!); if (kind === "target") { const c = st.matrix(); trs(mats, c, mk.position.x, 0.009, mk.position.z, 0.14, 1, 0.14); st.rigid(P["disc"]!, c, M["marker-target"]!); } }
      else if (kind === "landing") { const c = st.matrix(); trs(mats, c, mk.position.x, 0.009, mk.position.z, r, 1, r, Math.PI / 4); st.rigid(P["cross"]!, c, M["marker-landing"]!); }
      else st.rigid(P["disc"]!, o, M["marker-note"]!);
    }
    this.backend.updateVertices?.(this.dynamic.start, this.dynamic.end - this.dynamic.start);
    this.backend.render(st.end(), look.highContrast ? this.styles.contrast : this.styles[d]);
    this.drawCalls = f.drawCount;
  }
}

/** ⚙️ The canvas layer: backend choice, sizing, loop, input and accessibility. */
export interface Scene3dOptions extends Scene3dRendererOptions {
  readonly canvas: HTMLCanvasElement;
  readonly backend?: "auto" | "webgl2" | "software";
  readonly maxPixelRatio?: number;
  readonly reducedMotion?: boolean | "auto";
  readonly rig?: RigKind;
  readonly onBackend?: (kind: string) => void;
}

/** 🕹️ Keys the canvas handles when focused (so a page can show the same help). */
export const SCENE3D_KEYS = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "+", "-", "0"] as const;

/** 📺️ The interactive scene on a canvas. */
export class Scene3d {
  readonly renderer: Scene3dRenderer;
  readonly rig: CameraRig;
  readonly backendKind: string;
  frameMs = 0;
  frames = 0;
  private snapshot: () => Snapshot = () => { throw new Error("scene3d: no snapshot source"); };
  private raf = 0;
  private running = false;
  private visible = true;
  private onScreen = true;
  private last = 0;
  private lastSnapshotTime = Number.NaN;
  private cssW = 1;
  private cssH = 1;
  private readonly reduced: () => boolean;
  private readonly pointers = new Map<number, { x: number; y: number }>();
  private readonly cleanup: (() => void)[] = [];
  private readonly ratio: number;
  private presenting: ((canvas: HTMLCanvasElement) => void) | null = null;

  readonly options: Scene3dOptions;
  constructor(options: Scene3dOptions, backend: RenderBackend, kind: string) {
    this.options = options;
    this.backendKind = kind;
    this.renderer = new Scene3dRenderer(backend, options);
    this.rig = createCameraRig(options.rig ?? "broadcast");
    const media = typeof matchMedia === "function" ? matchMedia("(prefers-reduced-motion: reduce)") : null;
    this.reduced = () => (options.reducedMotion === "auto" || options.reducedMotion === undefined ? media?.matches === true : options.reducedMotion);
    this.ratio = options.maxPixelRatio ?? 2;
    if (backend instanceof SoftwareBackend) this.presenting = (canvas) => backend.present(canvas, ImageData as never);
    this.attach();
  }

  private pixelRatio(): number {
    const dpr = typeof devicePixelRatio === "number" ? devicePixelRatio : 1;
    return Math.min(dpr, this.ratio) * (this.renderer.backend.kind === "software" ? 0.5 : 1);
  }

  /** 📐️ Resizes the backing store to the CSS size at the capped pixel ratio. */
  resize(cssWidth = this.options.canvas.clientWidth, cssHeight = this.options.canvas.clientHeight): void {
    this.cssW = Math.max(1, cssWidth);
    this.cssH = Math.max(1, cssHeight);
    this.renderer.backend.resize(this.cssW, this.cssH, this.pixelRatio());
  }

  /** 🔀️ Changes the camera rig; free orbit starts where the camera is. */
  setRig(kind: RigKind): void {
    if (kind === "orbit" && this.rig.kind !== "orbit") this.rig.orbit = orbitFromPose(this.rig.pose);
    setRig(this.rig, kind);
  }

  /** 🖼️ Draws one frame of `snapshot` (the caller's own loop); `dtS` is wall time for the camera. */
  draw(snapshot: Snapshot, dtS: number): void {
    const t0 = performance.now(), aspect = this.cssW / this.cssH;
    this.renderer.look.calm = this.reduced();
    this.renderer.look.viewportPx = this.cssH;
    const pose = updateCamera(this.rig, snapshot, aspect, dtS, this.reduced(), this.court(snapshot.discipline), snapshot.selectedId);
    const dt = Number.isNaN(this.lastSnapshotTime) ? 0 : snapshot.timeS - this.lastSnapshotTime;
    this.lastSnapshotTime = snapshot.timeS;
    this.renderer.render(snapshot, pose, aspect, dt);
    this.presenting?.(this.options.canvas);
    this.frameMs += (performance.now() - t0 - this.frameMs) * 0.1;
    this.frames++;
  }

  /** ▶️ Starts the loop drawing `source()` every animation frame; it sleeps while the page is hidden or the canvas is off screen. */
  start(source: () => Snapshot): void {
    this.snapshot = source;
    if (this.running) return;
    this.running = true;
    this.last = performance.now();
    this.schedule();
  }

  /** ⏹️ Stops the loop. */
  stop(): void {
    this.running = false;
    cancelAnimationFrame(this.raf);
  }

  private schedule(): void {
    if (!this.running || !this.visible || !this.onScreen) return;
    cancelAnimationFrame(this.raf);
    this.raf = requestAnimationFrame((now) => {
      const dt = Math.min((now - this.last) / 1000, 0.1);
      this.last = now;
      this.draw(this.snapshot(), dt);
      this.schedule();
    });
  }

  private attach(): void {
    const c = this.options.canvas, on = (el: HTMLElement | Document | Window, type: string, fn: (e: never) => void, opt?: AddEventListenerOptions): void => {
      el.addEventListener(type, fn as EventListener, opt);
      this.cleanup.push(() => el.removeEventListener(type, fn as EventListener));
    };
    c.style.touchAction = "none";
    if (!c.hasAttribute("tabindex")) c.tabIndex = 0;
    if (typeof ResizeObserver === "function") {
      const ro = new ResizeObserver(() => { this.resize(); });
      ro.observe(c);
      this.cleanup.push(() => ro.disconnect());
    }
    if (typeof IntersectionObserver === "function") {
      const io = new IntersectionObserver((entries) => { this.onScreen = entries.some((e) => e.isIntersecting); if (this.onScreen) { this.last = performance.now(); this.schedule(); } });
      io.observe(c);
      this.cleanup.push(() => io.disconnect());
    }
    if (typeof document !== "undefined") on(document, "visibilitychange", () => { this.visible = document.visibilityState !== "hidden"; if (this.visible) { this.last = performance.now(); this.schedule(); } });
    on(c, "pointerdown", (e: PointerEvent) => { c.setPointerCapture?.(e.pointerId); this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY }); });
    const end = (e: PointerEvent): void => { this.pointers.delete(e.pointerId); };
    on(c, "pointerup", end);
    on(c, "pointercancel", end);
    on(c, "pointermove", (e: PointerEvent) => {
      const prev = this.pointers.get(e.pointerId);
      if (!prev || this.rig.kind !== "orbit") return;
      const dx = e.clientX - prev.x, dy = e.clientY - prev.y, h = this.cssH;
      if (this.pointers.size === 1) this.rig.orbit = orbitRotate(this.rig.orbit, dx, dy, h);
      else if (this.pointers.size === 2) {
        const other = [...this.pointers.entries()].find(([id]) => id !== e.pointerId)![1], before = Math.hypot(prev.x - other.x, prev.y - other.y), after = Math.hypot(e.clientX - other.x, e.clientY - other.y);
        if (before > 0 && after > 0) this.rig.orbit = orbitZoom(this.rig.orbit, after / before);
        this.rig.orbit = orbitPan(this.rig.orbit, dx / 2, dy / 2, h);
      }
      this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    });
    on(c, "wheel", (e: WheelEvent) => { if (this.rig.kind !== "orbit") return; e.preventDefault(); this.rig.orbit = orbitZoom(this.rig.orbit, Math.exp(-e.deltaY * 0.0015)); }, { passive: false });
    on(c, "keydown", (e: KeyboardEvent) => {
      if (this.rig.kind !== "orbit") return;
      const next = orbitKey(this.rig.orbit, e.key, e.shiftKey, this.court(this.lastDiscipline()));
      if (next !== this.rig.orbit) { this.rig.orbit = next; e.preventDefault(); }
    });
    on(c, "dblclick", () => { if (this.rig.kind === "orbit") this.rig.orbit = orbitKey(this.rig.orbit, "0"); });
  }

  private court(discipline: Discipline): CourtSpec {
    return courtSpecOf(discipline, NET_HEIGHT_M[this.options.net]);
  }

  private lastDiscipline(): Discipline {
    try {
      return this.snapshot().discipline;
    } catch {
      return "indoor";
    }
  }

  /** 🧹️ Stops the loop, removes listeners and frees the backend. */
  dispose(): void {
    this.stop();
    for (const f of this.cleanup) f();
    this.renderer.backend.dispose();
  }
}

/** 🏭️ Creates the interactive scene: WebGL2 when available (`backend: "auto"`), else the software rasteriser at half resolution; `onBackend` tells which. Throws when `backend: "webgl2"` is demanded and unavailable. */
export function createScene3d(options: Scene3dOptions): Scene3d {
  const mode = options.backend ?? "auto";
  let backend: RenderBackend, kind = "webgl2";
  if (mode === "software") {
    backend = new SoftwareBackend(options.canvas.width || 320, options.canvas.height || 180);
    kind = "software";
  } else {
    try {
      backend = createWebGl2Backend(options.canvas);
    } catch (error) {
      if (mode === "webgl2") throw error;
      backend = new SoftwareBackend(options.canvas.width || 320, options.canvas.height || 180);
      kind = "software";
    }
  }
  options.onBackend?.(kind);
  const scene = new Scene3d(options, backend, kind);
  scene.resize();
  return scene;
}

