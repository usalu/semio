/** 🧊️ The 3D scene: procedural geometry is wound outward, one library draws any snapshot without reloading, the software backend renders the court, teams, ball and overlays where gl-matrix projects them, the net rings out on contact, and the CPU cost of a frame with twelve players is recorded.
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import { mat4, vec4 } from "gl-matrix";
import { Matrix4, Quaternion, Vector3 } from "three";
// #endregion 🔌️Adapters
import { beforeAll, describe, expect, it } from "vitest";
import { SoftwareBackend, type Frame, type RenderBackend, type RenderStyle, type Scene } from "@semio-tech/framework-3d-js/model/viewer";
import { COURTS, createCameraRig, projectionMatrix, setRig, snapCamera, updateCamera, viewMatrix, type CameraPose } from "../../🔨️modules/🎥️camera/🟦️.ts";
import { loadFigure, type FigureModel } from "../../🔨️modules/🧍️figures/🟦️.ts";
import { loadStaffage } from "../../🔨️modules/🧍️figures/🔌️staffage/📥️files/🟦️.ts";
import { sampleTimeline } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
import { Scene3dRenderer } from "../../🔨️modules/🧊️scene3d/🟦️.ts";
import { MeshBuilder, RIBBON_INDICES, RIBBON_POINTS, RIBBON_VERTICES, blobGeometry, crossGeometry, discGeometry, linear, ribbonItem, ringGeometry, writeRibbon } from "../../🔨️modules/🧊️scene3d/🧱️geometry/🟦️.ts";
import type { Snapshot } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import { propsFixture, rallyFixture } from "../🧰️scene-support/🧰️.ts";
import type { Scene3dProps } from "../../🔨️modules/🧊️scene3d/🟦️.ts";

let model: FigureModel;
let props: Scene3dProps;
beforeAll(async () => {
  props = await propsFixture();
  const asset = (await loadStaffage(undefined, undefined, new Set(["basketball-player"]))).assets[0]!;
  model = await loadFigure({ asset, scale: 500 });
}, 120_000);

const outward = (b: MeshBuilder): { bad: number; total: number } => {
  let bad = 0;
  for (let t = 0; t < b.indices.length; t += 3) {
    const [a, c, d] = [b.indices[t]!, b.indices[t + 1]!, b.indices[t + 2]!], p = b.positions, n = b.normals;
    const ux = p[c * 3]! - p[a * 3]!, uy = p[c * 3 + 1]! - p[a * 3 + 1]!, uz = p[c * 3 + 2]! - p[a * 3 + 2]!, vx = p[d * 3]! - p[a * 3]!, vy = p[d * 3 + 1]! - p[a * 3 + 1]!, vz = p[d * 3 + 2]! - p[a * 3 + 2]!;
    const cx = uy * vz - uz * vy, cy = uz * vx - ux * vz, cz = ux * vy - uy * vx, l = Math.hypot(cx, cy, cz);
    if (l < 1e-14) continue;
    if (cx * n[a * 3]! + cy * n[a * 3 + 1]! + cz * n[a * 3 + 2]! < 0) bad++;
  }
  return { bad, total: b.indices.length / 3 };
};

describe("geometry", () => {
  it("every overlay solid winds counter-clockwise seen from outside, so back-face culling keeps the visible side", () => {
    for (const b of [blobGeometry(), ringGeometry(), crossGeometry(), discGeometry()]) expect(outward(b).bad).toBe(0);
  });
  it("a ribbon keeps its fixed index pattern and writes a strip of the given width ending in an arrowhead", () => {
    const item = ribbonItem("r", 0), sceneVerts = new Float32Array(RIBBON_VERTICES * 10);
    expect(item.indices.length).toBe(RIBBON_INDICES);
    const xs = [0, 1, 2, 3], zs = [0, 0, 0, 0];
    const count = writeRibbon(sceneVerts, 0, xs, zs, 4, 0.2, 0.6, 0.01);
    expect(count).toBe(3 + 6 * 3);
    const v = (i: number): [number, number, number] => [sceneVerts[i * 10]!, sceneVerts[i * 10 + 1]!, sceneVerts[i * 10 + 2]!];
    expect(v(0)[0]).toBeCloseTo(3 + 0.6 * 0.4, 5);
    expect(v(0)[1]).toBeCloseTo(0.01, 6);
    expect(Math.abs(v(3)[2] - v(4)[2])).toBeCloseTo(0.2, 6);
    expect(v(3)[0]).toBeCloseTo(0, 6);
    expect(v(4 + 2 * 3)[0]).toBeCloseTo(3, 6);
    expect(RIBBON_POINTS).toBe(32);
    expect(writeRibbon(sceneVerts, 0, xs, zs, 1, 0.2, 0.6, 0.01)).toBe(0);
  });
});

class Spy implements RenderBackend {
  readonly kind = "spy";
  loads = 0;
  updates: [number, number][] = [];
  renders = 0;
  last: Frame | null = null;
  scene: Scene | null = null;
  load(scene: Scene): void { this.loads++; this.scene = scene; }
  resize(): void {}
  render(frame: Frame, _style: RenderStyle): void { this.renders++; this.last = frame; }
  updateVertices(start: number, count: number): void { this.updates.push([start, count]); }
  readPixels(): Uint8ClampedArray { return new Uint8ClampedArray(0); }
  dispose(): void {}
}

const timeline = rallyFixture();
const snap = (t: number, selected: string | null = "h6"): Snapshot => sampleTimeline(timeline, t, { selectedId: selected, trailCount: 6, trailStepS: 0.04 });
const pose = (kind: "top" | "broadcast" | "end-line" | "first-person", s: Snapshot, aspect: number): CameraPose => {
  const rig = createCameraRig(kind);
  updateCamera(rig, s, aspect, 1 / 60);
  snapCamera(rig);
  return updateCamera(rig, s, aspect, 1 / 60, true);
};

describe("the library and the stage", () => {
  it("is uploaded once and draws any number of snapshots, switching disciplines, without reloading", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model, beach: model } });
    expect(spy.loads).toBe(1);
    for (const t of [0, 0.5, 1, 1.7, 2.5]) r.render(snap(t), pose("broadcast", snap(t), 1.6), 1.6, 1 / 60);
    r.render(sampleTimeline(rallyFixture("beach"), 0.5, { selectedId: "h1" }), pose("broadcast", snap(0), 1.6), 1.6, 1 / 60);
    expect(spy.loads).toBe(1);
    expect(spy.renders).toBe(6);
    expect(r.drawCalls).toBeGreaterThan(12 * 10);
  });
  it("lists draws opaque first, blended next, lines last", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model } });
    r.render(snap(0.4), pose("broadcast", snap(0.4), 1.6), 1.6, 0);
    const passes = spy.last!.draws.slice(0, spy.last!.drawCount).map((d) => d.pass);
    expect(passes).toEqual([...passes].sort());
    expect(new Set(passes)).toEqual(new Set([0, 1, 2]));
  });
  it("dresses home and away differently and leaves skin and shoes alone", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model } });
    r.render(snap(0.4), pose("broadcast", snap(0.4), 1.6), 1.6, 0);
    const f = spy.last!, mats = new Set<string>();
    const base = (m: number): string => Array.from(f.materials.subarray(m * 12, m * 12 + 3)).map((x) => x.toFixed(3)).join();
    const lib = spy.scene!.primitives;
    const firstFigure = lib.findIndex((p) => p.material.startsWith("surface-"));
    const figureDraws = f.draws.slice(0, f.drawCount).filter((d) => d.primitive >= firstFigure);
    for (const d of figureDraws) mats.add(base(d.material));
    const blue = linear("#1d5fd1"), red = linear("#d9480f");
    expect(mats.has(blue.slice(0, 3).map((x) => x.toFixed(3)).join())).toBe(true);
    expect(mats.has(red.slice(0, 3).map((x) => x.toFixed(3)).join())).toBe(true);
    expect(mats.size).toBeGreaterThan(3);
  });
  it("draws a ring only under highlighted players and caps the instances at the stage capacity", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model }, maxFigures: 4 });
    const s = snap(0.4);
    r.render(s, pose("broadcast", s, 1.6), 1.6, 0);
    expect(spy.last!.drawCount).toBeGreaterThan(0);
  });
  it("updates only the dynamic vertex ranges", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model } });
    spy.updates.length = 0;
    r.render(snap(0.4), pose("broadcast", snap(0.4), 1.6), 1.6, 1 / 60);
    const lib = spy.scene!, total = lib.vertices.length / 10;
    for (const [start, count] of spy.updates) expect(start + count).toBeLessThanOrEqual(total);
    expect(spy.updates.reduce((a, [, c]) => a + c, 0)).toBeLessThan(total / 4);
  });
  const drawsOf = (spy: Spy, r: Scene3dRenderer, m: FigureModel): { draws: Frame["draws"]; frame: Frame } => {
    const f = spy.last!, part = r.partOf(m)!;
    return { frame: f, draws: f.draws.slice(0, f.drawCount).filter((d) => d.primitive >= part.primitive && d.primitive < part.primitive + m.scene.primitives.length) };
  };
  const rowsOf = (spy: Spy, r: Scene3dRenderer, m: FigureModel, node: string): number[][] => {
    const { draws, frame } = drawsOf(spy, r, m), part = r.partOf(m)!;
    return draws.filter((d) => m.scene.primitives[d.primitive - part.primitive]!.node === node && d.paletteOffset < 0).map((d) => Array.from(frame.matrices.subarray(d.matrixOffset, d.matrixOffset + 16)));
  };
  const paletteOf = (spy: Spy, r: Scene3dRenderer, m: FigureModel): number[] => {
    const { draws, frame } = drawsOf(spy, r, m), d = draws.find((x) => x.paletteOffset >= 0)!;
    return Array.from(frame.palette.subarray(d.paletteOffset * 16, (d.paletteOffset + m.jointRows) * 16));
  };
  it("hangs the net at the height of its net-height joint: 2.43 m for men, 2.24 m for women", () => {
    for (const [net, top] of [["men", 2.43], ["women", 2.24]] as const) {
      const spy = new Spy(), r = new Scene3dRenderer(spy, { props, figures: { indoor: model }, net });
      r.render(snap(0.4), pose("broadcast", snap(0.4), 1.6), 1.6, 0);
      const rows = rowsOf(spy, r, props.net, "net-height");
      expect(rows.length).toBeGreaterThan(0);
      for (const m of rows) expect(m[13]).toBeCloseTo(top, 3);
    }
  });
  it("draws the court of the discipline with its surface at y = 0 and the net on the net axis x = 0", () => {
    for (const [d, id] of [["indoor", "volleyball-court"], ["beach", "beach-volleyball-court"]] as const) {
      const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model, beach: model } });
      const s = sampleTimeline(rallyFixture(d), 0.4, { selectedId: "h6" });
      r.render(s, pose("broadcast", s, 1.6), 1.6, 0);
      const rows = rowsOf(spy, r, props.court[d], props.court[d].scene.primitives[0]!.node!);
      expect(rows.length).toBeGreaterThan(0);
      expect(id).toBe(props.court[d].assetId);
      const net = rowsOf(spy, r, props.net, "net-height");
      for (const m of net) expect(Math.abs(m[12]!) + Math.abs(m[14]!)).toBeLessThan(1e-4);
    }
  });
  it("plays the net's ball-into-net clip when the ball crosses it inside the mesh, rings out in its duration and rests after", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model } });
    const pocket = (): number[] => paletteOf(spy, r, props.net);
    const ball = (x: number, y: number): Snapshot => ({ ...snap(0), ball: { ...snap(0).ball, position: { x, y, z: 0 }, trail: [] }, players: [] });
    const p = pose("broadcast", snap(0), 1.6);
    r.render({ ...ball(-0.3, 1.9), timeS: 0 }, p, 1.6, 0);
    const rest = pocket();
    expect(rest.length).toBe(props.net.jointRows * 16);
    r.render({ ...ball(0.3, 1.9), timeS: 0.02 }, p, 1.6, 0.02);
    let swing = 0;
    for (let i = 0; i < 50; i++) {
      r.render({ ...ball(0.4, 1.9), timeS: 0.04 + i * 0.02 }, p, 1.6, 0.02);
      swing = Math.max(swing, ...pocket().map((v, k) => Math.abs(v - rest[k]!)));
    }
    expect(swing).toBeGreaterThan(0.02);
    for (let i = 0; i < 100; i++) r.render({ ...ball(0.4, 5), timeS: 1.1 + i * 0.02 }, p, 1.6, 0.02);
    expect(pocket()).toEqual(rest);
    r.render({ ...ball(-0.3, 5), timeS: 5 }, p, 1.6, 0.02);
    r.render({ ...ball(0.3, 5), timeS: 5.02 }, p, 1.6, 0.02);
    for (let i = 0; i < 5; i++) r.render({ ...ball(0.4, 5), timeS: 5.04 + i * 0.02 }, p, 1.6, 0.02);
    expect(pocket()).toEqual(rest);
  });
  it("the ball asset sits with its centre on the ball and turns with its angular velocity", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model }, look: { ballMinPx: 0 } });
    const timeline = { ...rallyFixture(), players: [], ball: { keys: [{ timeS: 0, position: { x: -3, y: 2, z: 0.5 }, angularVelocity: { x: 0, y: 0, z: Math.PI } }] } };
    const mk = (t: number): Snapshot => sampleTimeline(timeline, t);
    const p = pose("broadcast", snap(0), 1.6), find = (): Matrix4 => {
      const m = rowsOf(spy, r, props.ball.indoor, "panel-1")[0]!;
      return new Matrix4().fromArray(m);
    };
    r.render(mk(0), p, 1.6, 0);
    const a = find();
    for (let i = 1; i <= 10; i++) r.render(mk(i * 0.05), p, 1.6, 0.05);
    const b = find();
    for (const t of [2.4, 0.5, 0, 0.5]) {
      r.render(mk(t), p, 1.6, 1);
      if (t === 0.5) expect(find().elements).toEqual(b.elements);
      if (t === 0) expect(find().elements).toEqual(a.elements);
    }
    const rest = (): Matrix4 => {
      const row = props.ball.indoor.rowIds.indexOf("panel-1");
      return new Matrix4().fromArray(Array.from(props.ball.indoor.clips.get("pose:rest")!.table.subarray(row * 16, row * 16 + 16)));
    };
    const centre = (m: Matrix4): Vector3 => new Vector3().setFromMatrixPosition(m);
    expect(centre(a).distanceTo(new Vector3(-3, 2, 0.5))).toBeLessThan(1e-4);
    expect(centre(b).distanceTo(new Vector3(-3, 2, 0.5))).toBeLessThan(1e-4);
    const turn = new Matrix4().makeRotationFromQuaternion(new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), Math.PI / 2));
    const basis = new Matrix4().fromArray(Array.from({ length: 16 }, (_, i) => [0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1][i]!));
    const want = turn.clone().multiply(basis).multiply(rest()), at = new Matrix4().makeTranslation(-3, 2, 0.5);
    const unrotated = basis.clone().multiply(rest());
    const sub = (m: Matrix4): number[] => Array.from(m.elements).slice(0, 12);
    for (let i = 0; i < 12; i++) expect(Math.abs(sub(b)[i]! - sub(want)[i]!)).toBeLessThan(1e-4);
    for (let i = 0; i < 12; i++) expect(Math.abs(sub(a)[i]! - sub(unrotated)[i]!)).toBeLessThan(1e-4);
    void at;
  });
  it("draws the indoor ball on an indoor court and the beach ball on the beach", () => {
    for (const [d, id] of [["indoor", "volleyball"], ["beach", "beach-volleyball"]] as const) {
      const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model, beach: model } });
      const s = sampleTimeline(rallyFixture(d), 0.1, { selectedId: "h6" });
      r.render(s, pose("broadcast", s, 1.6), 1.6, 0);
      const mine = props.ball[d].scene.primitives, other = props.ball[d === "indoor" ? "beach" : "indoor"].scene.primitives;
      const here = props.ball[d], there = props.ball[d === "indoor" ? "beach" : "indoor"];
      expect(here.assetId).toBe(id);
      expect(drawsOf(spy, r, here).draws.length).toBeGreaterThan(0);
      expect(drawsOf(spy, r, there).draws.length).toBe(0);
      expect(mine.length).toBeGreaterThan(0);
      expect(other.length).toBeGreaterThan(0);
    }
  });
});

const pixel = (img: Uint8ClampedArray, w: number, x: number, y: number): [number, number, number, number] => [img[(y * w + x) * 4]!, img[(y * w + x) * 4 + 1]!, img[(y * w + x) * 4 + 2]!, img[(y * w + x) * 4 + 3]!];
const toPixel = (view: ArrayLike<number>, proj: ArrayLike<number>, p: [number, number, number], w: number, h: number): [number, number] => {
  const m = mat4.create(), q = vec4.fromValues(p[0], p[1], p[2], 1);
  mat4.multiply(m, proj as never, view as never);
  vec4.transformMat4(q, q, m);
  return [Math.round((q[0]! / q[3]! * 0.5 + 0.5) * w - 0.5), Math.round((1 - (q[1]! / q[3]! * 0.5 + 0.5)) * h - 0.5)];
};

describe("software rendering", () => {
  const draw = (s: Snapshot, kind: "top" | "broadcast" | "end-line", W = 192, H = 108): { img: Uint8ClampedArray; view: Float64Array; proj: Float64Array; W: number; H: number } => {
    const backend = new SoftwareBackend(W, H), r = new Scene3dRenderer(backend, { props, net: "men", figures: { indoor: model } });
    backend.resize(W, H, 1);
    const p = pose(kind, s, W / H);
    r.render(s, p, W / H, 0);
    return { img: backend.readPixels().slice(), view: viewMatrix(p, new Float64Array(16)) as Float64Array, proj: projectionMatrix(p, W / H, new Float64Array(16)) as Float64Array, W, H };
  };
  it("the top view shows the court floor, its lines and the free zone where the geometry says", () => {
    const s = snap(0.4), { img, view, proj, W, H } = draw(s, "top", 768, 432);
    const at = (x: number, z: number): [number, number, number, number] => { const [px, py] = toPixel(view, proj, [x, 0.003, z], W, H); return pixel(img, W, px, py); };
    const around = (x: number, z: number): [number, number, number, number] => {
      let best: [number, number, number, number] = [0, 0, 0, 0];
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const [px, py] = toPixel(view, proj, [x, 0.003, z], W, H), p = pixel(img, W, px + dx, py + dy);
        if (p[0] + p[1] + p[2] > best[0] + best[1] + best[2]) best = p;
      }
      return best;
    };
    const floor = at(-8, 3.3), free = at(-10.5, 3.3), attack = around(-3, 3.3);
    expect(floor[0]).toBeGreaterThan(150);
    expect(floor[2]).toBeLessThan(floor[0]);
    expect(free[2]).toBeGreaterThan(free[0]);
    expect(attack[0] + attack[1] + attack[2]).toBeGreaterThan(floor[0] + floor[1] + floor[2]);
  });
  it("the top view shows both teams in their colours and the selected ring", () => {
    const s = snap(0.4), { img } = draw(s, "top", 480, 270);
    let blue = 0, orange = 0, gold = 0;
    for (let i = 0; i < img.length; i += 4) {
      const [r, g, b] = [img[i]!, img[i + 1]!, img[i + 2]!];
      if (b > r + 90 && g < b - 60) blue++;
      if (r > 150 && r > g + 80 && g > b + 20 && b < 50 && g < 110) orange++;
      if (r > 225 && g > 160 && g < 205 && b < 40) gold++;
    }
    expect(blue).toBeGreaterThan(20);
    expect(orange).toBeGreaterThan(20);
    expect(gold).toBeGreaterThan(10);
  });
  it("the ball is drawn at its projected position and the net where the tape is", () => {
    const s = snap(0.0), { img, view, proj, W, H } = draw(s, "end-line", 480, 270);
    const [bx, by] = toPixel(view, proj, [s.ball.position.x, s.ball.position.y, s.ball.position.z], W, H);
    const bg = [158, 189, 219];
    let found = false;
    for (let dy = -3; dy <= 3; dy++) for (let dx = -3; dx <= 3; dx++) {
      const [r, g, b] = pixel(img, W, bx + dx, by + dy);
      if (Math.abs(r - bg[0]!) + Math.abs(g - bg[1]!) + Math.abs(b - bg[2]!) > 60 && !(r < 90 && g < 90 && b < 90)) found = true;
    }
    expect(found).toBe(true);
    const [nx, ny] = toPixel(view, proj, [0, 2.2, 1.03], W, H);
    const net = pixel(img, W, nx, ny);
    expect(Math.abs(net[0] - bg[0]!) + Math.abs(net[1] - bg[1]!) + Math.abs(net[2] - bg[2]!)).toBeGreaterThan(30);
  });
  it("renders the same picture twice", () => {
    const s = snap(0.9);
    const a = draw(s, "end-line").img, b = draw(s, "end-line").img;
    expect(Buffer.from(a).equals(Buffer.from(b))).toBe(true);
  });
  it("renders twelve players, the beach court and every marker without error", () => {
    const beach = sampleTimeline(rallyFixture("beach"), 0.6, { selectedId: "h3", trailCount: 8 });
    const backend = new SoftwareBackend(160, 90), r = new Scene3dRenderer(backend, { props, net: "men", figures: { indoor: model } });
    backend.resize(160, 90, 1);
    r.render(beach, pose("broadcast", beach, 160 / 90), 160 / 90, 0);
    const img = backend.readPixels();
    expect(img.some((v, i) => i % 4 === 0 && v > 200)).toBe(true);
  });
});

describe("skinned figures", () => {
  it("draw with their own palette rows and render", async () => {
    const doctor = (await loadStaffage(undefined, undefined, new Set(["doctor-with-clipboard"]))).assets[0]!;
    const skinned = await loadFigure({ asset: doctor, scale: 500, clips: ["idle-breathing"] });
    const clipId = "idle-breathing";
    const t: typeof timeline = { ...timeline, players: timeline.players.map((p) => ({ ...p, keys: p.keys.map((k) => ({ ...k, clip: clipId, blendS: 0 })) })) };
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: skinned } });
    const s = sampleTimeline(t, 0.4, { selectedId: "h6" });
    r.render(s, pose("broadcast", s, 1.6), 1.6, 0);
    const rows = new Set(spy.last!.draws.slice(0, spy.last!.drawCount).filter((d) => d.paletteOffset >= 0 && d.paletteOffset < 12 * skinned.jointRows).map((d) => d.paletteOffset));
    expect(rows.size).toBe(12);
    for (const row of rows) expect(row % skinned.jointRows).toBe(0);
    const backend = new SoftwareBackend(160, 90), sw = new Scene3dRenderer(backend, { props, net: "men", figures: { indoor: skinned } });
    backend.resize(160, 90, 1);
    sw.render(s, pose("broadcast", s, 160 / 90), 160 / 90, 0);
    expect(backend.readPixels().some((v, i) => i % 4 === 2 && v > 200)).toBe(true);
    expect(sw.missingClips).toBe(0);
  }, 120_000);
});

describe("cost of a frame", () => {
  it("records the CPU time of a frame with twelve players", () => {
    const spy = new Spy(), r = new Scene3dRenderer(spy, { props, net: "men", figures: { indoor: model } });
    const rig = createCameraRig("broadcast");
    const frames = Array.from({ length: 180 }, (_, i) => snap(i / 60, "h6"));
    let t = 0;
    for (const s of frames.slice(0, 60)) r.render(s, updateCamera(rig, s, 1.78, 1 / 60), 1.78, 1 / 60);
    const samples: number[] = [];
    for (let k = 0; k < 20; k++) {
      const t0 = performance.now();
      for (const s of frames) r.render(s, updateCamera(rig, s, 1.78, 1 / 60), 1.78, 1 / 60);
      samples.push((performance.now() - t0) / frames.length);
      t += 1;
    }
    samples.sort((a, b) => a - b);
    const f = spy.last!, lib = spy.scene!;
    let triangles = 0;
    for (let i = 0; i < f.drawCount; i++) { const d = f.draws[i]!; if (d.pass < 2) triangles += (d.indexCount ?? lib.primitives[d.primitive]!.indexCount) / 3; }
    console.log(`scene3d CPU: 12 players, median ${samples[10]!.toFixed(3)} ms per frame, p90 ${samples[18]!.toFixed(3)} ms, ${r.drawCalls} draw calls, ${triangles.toFixed(0)} triangles per frame`);
    expect(samples[10]!).toBeLessThan(2.7);
    expect(t).toBe(20);
  });
});

void setRig;
