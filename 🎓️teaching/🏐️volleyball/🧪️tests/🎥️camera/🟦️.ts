/** 🎥️ Camera rigs: matrices equal gl-matrix and the numpy oracle, the spring equals scipy, every rig frames what it promises, transitions converge, input is bounded.
 * @see ./🐍️.py — the numpy and scipy oracle that writes `🧫️fixtures/🎥️camera/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { mat4 } from "gl-matrix";
// #endregion 🔌️Adapters
import { describe, expect, it } from "vitest";
import { COURTS, RIGS, createCameraRig, dampStep, defaultOrbit, gazeOf, goalOf, orbitFromPose, orbitKey, orbitPan, orbitRotate, orbitZoom, orthographicMatrix, perspectiveMatrix, projectionMatrix, setRig, snapCamera, updateCamera, viewMatrix, type CameraGoal, type RigKind } from "../../🔨️modules/🎥️camera/🟦️.ts";
import { sampleTimeline } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
import { rallyFixture } from "../🧰️scene-support/🧰️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(resolve(here, "../../🧫️fixtures/🎥️camera/🔣️.json"), "utf8")) as {
  views: { eye: number[]; target: number[]; up: number[]; matrix: number[] }[];
  projections: { fovY: number; aspect: number; near: number; far: number; orthoHeight: number; perspective: number[]; orthographic: number[] }[];
  springs: { x0: number; v0: number; goal: number; omega: number; times: number[]; expected: number[][] }[];
};
const near = (a: ArrayLike<number>, b: ArrayLike<number>, tol: number): void => {
  expect(a.length).toBe(b.length);
  for (let i = 0; i < a.length; i++) expect(Math.abs(a[i]! - b[i]!)).toBeLessThanOrEqual(tol * (1 + Math.abs(b[i]!)));
};
const timeline = rallyFixture();
const snap = (t: number, selectedId: string | null = "h6") => sampleTimeline(timeline, t, { selectedId });
const project = (view: ArrayLike<number>, proj: ArrayLike<number>, p: [number, number, number]): [number, number, number] => {
  const m = new Float64Array(16);
  mat4.multiply(m as never, proj as never, view as never);
  const w = m[3]! * p[0] + m[7]! * p[1] + m[11]! * p[2] + m[15]!;
  return [(m[0]! * p[0] + m[4]! * p[1] + m[8]! * p[2] + m[12]!) / w, (m[1]! * p[0] + m[5]! * p[1] + m[9]! * p[2] + m[13]!) / w, (m[2]! * p[0] + m[6]! * p[1] + m[10]! * p[2] + m[14]!) / w];
};
const settle = (kind: RigKind, t: number, aspect = 16 / 9, seconds = 6) => {
  const rig = createCameraRig(kind);
  const s = snap(t);
  for (let i = 0; i < Math.round(seconds * 60); i++) updateCamera(rig, s, aspect, 1 / 60);
  return rig;
};

describe("matrices equal the oracles", () => {
  for (const [i, v] of fixture.views.entries()) {
    it(`look-at ${i} equals numpy and gl-matrix`, () => {
      const mine = viewMatrix({ eye: v.eye as never, target: v.target as never, up: v.up as never }, new Float64Array(16));
      near(mine, v.matrix, 1e-12);
      near(mine, mat4.lookAt(new Float64Array(16) as never, v.eye as never, v.target as never, v.up as never), 1e-12);
    });
  }
  for (const [i, p] of fixture.projections.entries()) {
    it(`projection ${i} equals numpy and gl-matrix`, () => {
      near(perspectiveMatrix(p.fovY, p.aspect, p.near, p.far, new Float64Array(16)), p.perspective, 1e-12);
      near(perspectiveMatrix(p.fovY, p.aspect, p.near, p.far, new Float64Array(16)), mat4.perspectiveNO(new Float64Array(16) as never, p.fovY, p.aspect, p.near, p.far), 1e-12);
      const hw = (p.orthoHeight * p.aspect) / 2, hh = p.orthoHeight / 2;
      near(orthographicMatrix(-hw, hw, -hh, hh, p.near, p.far, new Float64Array(16)), p.orthographic, 1e-12);
      near(orthographicMatrix(-hw, hw, -hh, hh, p.near, p.far, new Float64Array(16)), mat4.orthoNO(new Float64Array(16) as never, -hw, hw, -hh, hh, p.near, p.far), 1e-12);
    });
  }
  it("a pose with orthoBlend 0 and 1 gives the perspective and orthographic matrices", () => {
    const pose = { eye: [0, 10, 0] as [number, number, number], target: [0, 0, 0] as [number, number, number], up: [1, 0, 0] as [number, number, number], fovY: 0.8, orthoHeight: 12, orthoBlend: 0, near: 0.1, far: 150 };
    near(projectionMatrix(pose, 1.5, new Float64Array(16)), perspectiveMatrix(0.8, 1.5, 0.1, 150, new Float64Array(16)), 1e-12);
    near(projectionMatrix({ ...pose, orthoBlend: 1 }, 1.5, new Float64Array(16)), orthographicMatrix(-9, 9, -6, 6, 0.1, 150, new Float64Array(16)), 1e-12);
    const half = projectionMatrix({ ...pose, orthoBlend: 0.5 }, 1.5, new Float64Array(16));
    const a = perspectiveMatrix(2 * Math.atan(0.6), 1.5, 0.1, 150, new Float64Array(16)), b = orthographicMatrix(-9, 9, -6, 6, 0.1, 150, new Float64Array(16));
    near(half, Array.from(a, (x, i) => (x + b[i]!) / 2), 1e-12);
  });
});

describe("critically damped spring", () => {
  for (const [i, s] of fixture.springs.entries()) {
    it(`case ${i} equals scipy DOP853`, () => {
      const out = { x: 0, v: 0 };
      s.times.forEach((t, k) => {
        dampStep(s.x0, s.v0, s.goal, s.omega, t, out);
        expect(Math.abs(out.x - s.expected[k]![0]!)).toBeLessThan(1e-8);
        expect(Math.abs(out.v - s.expected[k]![1]!)).toBeLessThan(1e-8);
      });
    });
  }
  it("is independent of how a time span is divided", () => {
    const one = { x: 0, v: 0 }, two = { x: 0, v: 0 };
    dampStep(3, -2, 7, 9, 0.5, one);
    dampStep(3, -2, 7, 9, 0.25, two);
    dampStep(two.x, two.v, 7, 9, 0.25, two);
    expect(two.x).toBeCloseTo(one.x, 12);
    expect(two.v).toBeCloseTo(one.v, 12);
  });
  it("never overshoots its goal from rest", () => {
    const o = { x: 0, v: 0 };
    let x = 0, v = 0;
    for (let i = 0; i < 400; i++) {
      dampStep(x, v, 1, 8, 1 / 60, o);
      x = o.x; v = o.v;
      expect(x).toBeLessThanOrEqual(1 + 1e-12);
    }
    expect(x).toBeCloseTo(1, 6);
  });
});

describe("rigs", () => {
  const court = COURTS.indoor;
  it("first person: eyes at the player's head, looking at the ball inside the head-turn limits", () => {
    const s = snap(0.4), p = s.players.find((q) => q.id === "h6")!;
    const g = goalOf({ eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, ortho: false, orthoHeight: 1, omega: 1 }, "first-person", s, 16 / 9);
    expect(g.eye[1]).toBeCloseTo(1.75, 6);
    expect(Math.hypot(g.eye[0] - p.position.x, g.eye[2] - p.position.z)).toBeCloseTo(0.12, 6);
    const dir = [g.target[0] - g.eye[0], g.target[1] - g.eye[1], g.target[2] - g.eye[2]], l = Math.hypot(...dir);
    const toBall = [s.ball.position.x - g.eye[0], s.ball.position.y - g.eye[1], s.ball.position.z - g.eye[2]], bl = Math.hypot(...toBall);
    const cos = (dir[0]! * toBall[0]! + dir[1]! * toBall[1]! + dir[2]! * toBall[2]!) / (l * bl);
    expect(cos).toBeGreaterThan(0.999);
  });
  it("first person: the head stops at its limits when the ball is behind", () => {
    const eye = { x: 0, y: 1.75, z: 0 };
    const behind = gazeOf(eye, 0, { x: -10, y: 1.75, z: 0.5 });
    expect(behind.limited).toBe(true);
    expect(Math.abs(behind.yaw)).toBeCloseTo((80 * Math.PI) / 180, 12);
    const front = gazeOf(eye, 0, { x: 8, y: 3, z: 2 });
    expect(front.limited).toBe(false);
    expect(front.yaw).toBeCloseTo(Math.atan2(2, 8), 12);
    expect(gazeOf(eye, 0, { x: 0.3, y: 30, z: 0 }).pitch).toBeCloseTo((55 * Math.PI) / 180, 12);
    const right = gazeOf(eye, Math.PI / 2, { x: 0, y: 1.75, z: 6 });
    expect(right.yaw).toBeCloseTo(0, 12);
  });
  it("third person: behind and above the selected player, looking ahead of them", () => {
    const s = snap(0.2), p = s.players.find((q) => q.id === "h6")!;
    const g = goalOf({ eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, ortho: false, orthoHeight: 1, omega: 1 }, "third-person", s, 1.6);
    const ahead = (g.eye[0] - p.position.x) * Math.cos(p.facingRad) + (g.eye[2] - p.position.z) * Math.sin(p.facingRad);
    expect(ahead).toBeCloseTo(-4.5, 6);
    expect(g.eye[1] - p.position.y).toBeCloseTo(2.6, 6);
    const [x, y] = project(viewMatrix(g, new Float64Array(16)), perspectiveMatrix(g.fovY, 1.6, 0.1, 200, new Float64Array(16)), [p.position.x, 1, p.position.z]);
    expect(Math.abs(x)).toBeLessThan(1);
    expect(Math.abs(y)).toBeLessThan(1);
  });
  for (const aspect of [0.5, 1, 16 / 9, 3]) {
    for (const kind of ["top", "side"] as const) {
      it(`${kind} (orthographic) shows the whole court at aspect ${aspect.toFixed(2)}`, () => {
        const rig = settle(kind, 0, aspect, 3);
        const view = viewMatrix(rig.pose, new Float64Array(16)), proj = projectionMatrix(rig.pose, aspect, new Float64Array(16));
        for (const [x, z] of [[-9, -4.5], [-9, 4.5], [9, -4.5], [9, 4.5], [0, 0]] as const) {
          const [px, py] = project(view, proj, [x, kind === "top" ? 0 : 0, z]);
          expect(Math.abs(px), `${kind} x ${x},${z}`).toBeLessThanOrEqual(1.0001);
          expect(Math.abs(py), `${kind} y ${x},${z}`).toBeLessThanOrEqual(1.0001);
        }
        expect(rig.pose.orthoBlend).toBeGreaterThan(0.999);
      });
    }
  }
  it("top: our side is at the bottom of the picture, the player's right is the picture's right", () => {
    const rig = settle("top", 0);
    const view = viewMatrix(rig.pose, new Float64Array(16)), proj = projectionMatrix(rig.pose, 16 / 9, new Float64Array(16));
    const ours = project(view, proj, [-6, 0, 0]), theirs = project(view, proj, [6, 0, 0]), right = project(view, proj, [0, 0, 3]), left = project(view, proj, [0, 0, -3]);
    expect(ours[1]).toBeLessThan(theirs[1]);
    expect(right[0]).toBeGreaterThan(left[0]);
  });
  it("side: along the net, our side left and the opponent's right", () => {
    const rig = settle("side", 0);
    const view = viewMatrix(rig.pose, new Float64Array(16)), proj = projectionMatrix(rig.pose, 16 / 9, new Float64Array(16));
    expect(project(view, proj, [-6, 0, 0])[0]).toBeLessThan(project(view, proj, [6, 0, 0])[0]);
    expect(project(view, proj, [0, 2.43, 0])[1]).toBeGreaterThan(project(view, proj, [0, 0, 0])[1]);
  });
  it("end line: behind our baseline, the net and the far baseline are in view", () => {
    const rig = settle("end-line", 0);
    expect(rig.pose.eye[0]).toBeLessThan(-court.lengthM / 2);
    const view = viewMatrix(rig.pose, new Float64Array(16)), proj = projectionMatrix(rig.pose, 16 / 9, new Float64Array(16));
    for (const p of [[0, 2.43, 0], [9, 0, 0], [0, 0, 4.5]] as const) expect(Math.abs(project(view, proj, [p[0], p[1], p[2]])[0])).toBeLessThan(1);
  });
  it("broadcast: elevated on the sideline, follows the ball along the court", () => {
    const a = settle("broadcast", 0.1), b = settle("broadcast", 1.4);
    expect(a.pose.eye[1]).toBeGreaterThan(5);
    expect(a.pose.eye[2]).toBeGreaterThan(court.widthM / 2);
    expect(b.pose.eye[0]).toBeGreaterThan(a.pose.eye[0]);
  });
  it("orbit: eye on the orbit sphere, looking at the target", () => {
    const rig = createCameraRig("orbit");
    rig.orbit = { target: [1, 1, -1], yaw: 0.7, pitch: 0.5, distance: 20 };
    updateCamera(rig, snap(0), 1.5, 1 / 60);
    expect(Math.hypot(rig.pose.eye[0] - 1, rig.pose.eye[1] - 1, rig.pose.eye[2] + 1)).toBeCloseTo(20, 9);
    expect(rig.pose.target).toEqual([1, 1, -1]);
  });
  it("every rig is deterministic", () => {
    for (const kind of RIGS) {
      const a = settle(kind, 0.7, 1.3, 1), b = settle(kind, 0.7, 1.3, 1);
      expect(a.pose).toEqual(b.pose);
    }
  });
});

describe("transitions", () => {
  it("a change of rig flies smoothly and converges to the new goal", () => {
    const rig = settle("top", 0), s = snap(0), start = [...rig.pose.eye];
    setRig(rig, "end-line");
    let last = start, maxStep = 0;
    for (let i = 0; i < 600; i++) {
      updateCamera(rig, s, 16 / 9, 1 / 60);
      maxStep = Math.max(maxStep, Math.hypot(rig.pose.eye[0] - last[0]!, rig.pose.eye[1] - last[1]!, rig.pose.eye[2] - last[2]!));
      last = [...rig.pose.eye];
    }
    const goal = goalOf({ eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, ortho: false, orthoHeight: 1, omega: 1 }, "end-line", s, 16 / 9);
    near(rig.pose.eye, goal.eye, 1e-3);
    near(rig.pose.target, goal.target, 1e-3);
    expect(rig.pose.orthoBlend).toBeLessThan(1e-3);
    expect(maxStep).toBeLessThan(2);
  });
  it("reduced motion snaps at once", () => {
    const rig = settle("top", 0), s = snap(0);
    setRig(rig, "end-line");
    updateCamera(rig, s, 16 / 9, 1 / 60, true);
    const goal: CameraGoal = goalOf({ eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, ortho: false, orthoHeight: 1, omega: 1 }, "end-line", s, 16 / 9);
    near(rig.pose.eye, goal.eye, 1e-12);
  });
  it("snapCamera puts the camera on its goal with no velocity", () => {
    const rig = createCameraRig("side");
    updateCamera(rig, snap(0), 1.2, 1 / 60);
    snapCamera(rig);
    expect(Array.from(rig.smooth.v).every((x) => x === 0)).toBe(true);
  });
});

describe("free orbit input", () => {
  const o = defaultOrbit();
  it("drag turns the orbit and clamps the pitch", () => {
    const r = orbitRotate(o, 100, 50, 800);
    expect(r.yaw).toBeCloseTo(o.yaw + (100 * Math.PI) / 800, 12);
    expect(orbitRotate(o, 0, 1e6, 800).pitch).toBeLessThanOrEqual(1.5);
    expect(orbitRotate(o, 0, -1e6, 800).pitch).toBeGreaterThanOrEqual(0.03);
  });
  it("pinch and keys zoom within bounds", () => {
    expect(orbitZoom(o, 2).distance).toBeCloseTo(o.distance / 2, 12);
    expect(orbitZoom(o, 1e9).distance).toBe(3);
    expect(orbitZoom(o, 1e-9).distance).toBe(80);
    expect(orbitKey(o, "+").distance).toBeLessThan(o.distance);
    expect(orbitKey(o, "-").distance).toBeGreaterThan(o.distance);
  });
  it("arrow keys turn, shift pans, zero resets, other keys are ignored", () => {
    expect(orbitKey(o, "ArrowRight").yaw).toBeGreaterThan(o.yaw);
    expect(orbitKey(o, "ArrowLeft").yaw).toBeLessThan(o.yaw);
    expect(orbitKey(o, "ArrowUp").pitch).toBeGreaterThan(o.pitch);
    expect(orbitKey(o, "ArrowLeft", true).target).not.toEqual(o.target);
    expect(orbitKey(orbitKey(o, "ArrowLeft"), "0")).toEqual(o);
    expect(orbitKey(o, "q")).toBe(o);
  });
  it("pan moves the target with the picture and stays over the court", () => {
    const p = orbitPan(o, 200, 0, 800);
    expect(p.target[1]).toBe(o.target[1]);
    expect(orbitPan(o, 1e7, 1e7, 800).target.every((x) => Math.abs(x) <= 18)).toBe(true);
    const far = orbitPan({ ...o, yaw: Math.PI }, 100, 0, 800);
    expect(far.target[2]).toBeLessThan(o.target[2]);
  });
  it("orbitFromPose reproduces the pose it came from", () => {
    const pose = { eye: [-12, 8, 5] as [number, number, number], target: [1, 1, 0] as [number, number, number] };
    const r = orbitFromPose(pose), rig = createCameraRig("orbit");
    rig.orbit = r;
    updateCamera(rig, snap(0), 1, 1 / 60);
    near(rig.pose.eye, pose.eye, 1e-9);
  });
});
