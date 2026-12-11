/** 🧊️ The axonometric camera: subject = the one projection of the 2D helpers, the depiction and the CAD scene plus the kernel viewer; oracle = three's `OrthographicCamera` with `lookAt` in the neutral frame (three's frame: right-handed, +Y up), built only from the azimuth and elevation of the fixture.
 *
 * The staffage world is x ahead, y up, z left; three's neutral frame is (z, y, x). Numbers are rounded to ten decimals on both sides (1e-9 tolerance of the old vitest file).
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://threejs.org/docs/#api/en/cameras/OrthographicCamera
 */
import { OrthographicCamera, Vector3 } from "three";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { cameraOf as viewerCamera, viewMatrix } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/📷️camera/🟦️.ts";
import type { AxonometricSpec, Vec3 } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { CAMERAS, axonometricCamera, nearness, project, projectAxonometric } from "../../🔨️modules/🎨️depiction/🔭️views/🟦️.ts";
import { ModelRequestError } from "../../🔨️modules/🧊️volume/🚫️refusal/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Case = { name: string; spec: AxonometricSpec; azimuthDeg: number; elevationDeg: number };
type Vectors = { cameras: Case[]; points: { camera: string; world: number[]; paper: number[]; depth: number }[] };
const vectors = fixture<Vectors>("🧊️axonometric-projection");
const r = (value: number): number => Math.round(value * 1e10) / 1e10 + 0;
const rs = (values: readonly number[]): number[] => values.map(r);
const v3 = (a: readonly number[]): Vec3 => ({ x: a[0]!, y: a[1]!, z: a[2]! });
const scatter: Vec3[] = Array.from({ length: 40 }, (_, i) => ({ x: Math.sin(i * 1.7) * 3, y: Math.cos(i * 2.3) * 2 + 1, z: Math.sin(i * 0.9 + 1) * 1.5 }));
const FREE: readonly [number, number][] = [[10, 5], [-120, 40], [75, 75], [0, 0]];
const REFUSED: readonly AxonometricSpec[] = [{ kind: "free", azimuthDeg: 181, elevationDeg: 10 }, { kind: "free", azimuthDeg: 0, elevationDeg: -1 }, { kind: "free", azimuthDeg: 0, elevationDeg: 76 }, { kind: "free", azimuthDeg: Number.NaN, elevationDeg: 10 }, { kind: "free", azimuthDeg: 0, elevationDeg: 99 }];

type Reference = { right: number[]; up: number[]; toward: number[]; normalisation: number; axisScale: number[]; picture: (p: Vec3) => { x: number; y: number; depth: number } };

function threeCamera(azimuthDeg: number, elevationDeg: number): Reference {
  const a = (azimuthDeg * Math.PI) / 180;
  const e = (elevationDeg * Math.PI) / 180;
  const toward = [Math.cos(e) * Math.cos(a), Math.sin(e), -Math.cos(e) * Math.sin(a)];
  const camera = new OrthographicCamera(-5, 5, 5, -5, 0.1, 100);
  camera.position.set(toward[2]! * 10, toward[1]! * 10, toward[0]! * 10);
  camera.up.set(0, 1, 0);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const inCamera = (p: Vec3): Vector3 => new Vector3(p.z, p.y, p.x).applyMatrix4(camera.matrixWorldInverse);
  const axis = (p: Vec3): number[] => { const q = inCamera(p); return [q.x, q.y, q.z + 10]; };
  const normalisation = 1 / Math.hypot(axis({ x: 0, y: 1, z: 0 })[0]!, axis({ x: 0, y: 1, z: 0 })[1]!);
  const basis = (row: number): number[] => { const x = new Vector3(1, 0, 0).applyMatrix4(camera.matrixWorldInverse), y = new Vector3(0, 1, 0).applyMatrix4(camera.matrixWorldInverse), z = new Vector3(0, 0, 1).applyMatrix4(camera.matrixWorldInverse); const o = new Vector3(0, 0, 0).applyMatrix4(camera.matrixWorldInverse); const pick = (v: Vector3): number => [v.x - o.x, v.y - o.y, v.z - o.z][row]!; return [pick(z), pick(y), pick(x)]; };
  const scale = (p: Vec3): number => { const q = axis(p); return normalisation * Math.hypot(q[0]!, q[1]!); };
  return {
    right: basis(0),
    up: basis(1),
    toward: basis(2),
    normalisation,
    axisScale: [scale({ x: 1, y: 0, z: 0 }), scale({ x: 0, y: 1, z: 0 }), scale({ x: 0, y: 0, z: 1 })],
    picture: (p) => { const q = axis(p); return { x: normalisation * q[0]!, y: normalisation * q[1]!, depth: normalisation * q[2]! }; },
  };
}

const referenceOf = (name: string): Reference => { const c = vectors.cameras.find((candidate) => candidate.name === name)!; return threeCamera(c.azimuthDeg, c.elevationDeg); };
const subjectCamera = (c: Case) => axonometricCamera(c.spec);
const ISO = (): Reference => referenceOf("isometric");

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "camera-vectors": {
      subject: () => ({
        projection: vectors.cameras.map((c) => {
          const k = subjectCamera(c);
          return { name: c.name, azimuthDeg: r(k.azimuthDeg), elevationDeg: r(k.elevationDeg), right: rs([k.right.x, k.right.y, k.right.z]), up: rs([k.up.x, k.up.y, k.up.z]), toward: rs([k.toward.x, k.toward.y, k.toward.z]), looking: rs([k.looking.x, k.looking.y, k.looking.z]), normalisation: r(k.normalisation), axisScale: rs([k.axisScale.x, k.axisScale.y, k.axisScale.z]) };
        }),
      }),
      oracle: () => ({
        projection: vectors.cameras.map((c) => {
          const k = threeCamera(c.azimuthDeg, c.elevationDeg);
          return { name: c.name, azimuthDeg: r(c.azimuthDeg), elevationDeg: r(c.elevationDeg), right: rs(k.right), up: rs(k.up), toward: rs(k.toward), looking: rs(k.toward.map((x) => -x)), normalisation: r(k.normalisation), axisScale: rs(k.axisScale) };
        }),
      }),
    },
    "hand-points": {
      subject: () => ({ projection: vectors.points.map((p) => { const c = vectors.cameras.find((candidate) => candidate.name === p.camera)!; const q = projectAxonometric(axonometricCamera(c.spec), v3(p.world)); return { camera: p.camera, world: p.world, picture: rs([q.x, q.y, q.depth]) }; }) }),
      oracle: () => ({ projection: vectors.points.map((p) => { const q = referenceOf(p.camera).picture(v3(p.world)); return { camera: p.camera, world: p.world, picture: rs([q.x, q.y, q.depth]) }; }) }),
    },
    "axis-scales": {
      subject: () => {
        const iso = axonometricCamera({ kind: "isometric" }).axisScale;
        const dim = axonometricCamera({ kind: "dimetric" }).axisScale;
        const unit = (axis: Vec3): number => Math.hypot(project("axonometric", axis).x, project("axonometric", axis).y);
        const diagonal = Math.hypot(project("axonometric", { x: 1, y: 0, z: 1 }).x, project("axonometric", { x: 1, y: 0, z: 1 }).y);
        const x = project("axonometric", { x: 1, y: 0, z: 0 });
        return { projection: { isometric: rs([iso.x, iso.y, iso.z]), dimetric: rs([dim.x, dim.y, dim.z]), freeVertical: FREE.map(([azimuthDeg, elevationDeg]) => r(axonometricCamera({ kind: "free", azimuthDeg, elevationDeg }).axisScale.y)), unitAhead: r(unit({ x: 1, y: 0, z: 0 })), unitUp: r(unit({ x: 0, y: 1, z: 0 })), isometricAheadAngleDeg: r(Math.atan2(x.y, x.x) * (180 / Math.PI)), diagonalToScale: Math.abs(diagonal - Math.SQRT2) < 5e-4 } };
      },
      oracle: () => {
        const iso = ISO();
        const dim = referenceOf("dimetric");
        const x = iso.picture({ x: 1, y: 0, z: 0 });
        const diagonal = iso.picture({ x: 1, y: 0, z: 1 });
        return { projection: { isometric: rs(iso.axisScale), dimetric: rs(dim.axisScale), freeVertical: FREE.map(([a, e]) => r(threeCamera(a, e).axisScale[1]!)), unitAhead: r(Math.hypot(x.x, x.y)), unitUp: r(Math.hypot(iso.picture({ x: 0, y: 1, z: 0 }).x, iso.picture({ x: 0, y: 1, z: 0 }).y)), isometricAheadAngleDeg: r(Math.atan2(x.y, x.x) * (180 / Math.PI)), diagonalToScale: Math.abs(Math.hypot(diagonal.x, diagonal.y) - Math.SQRT2) < 5e-4 } };
      },
    },
    "three-orthographic": {
      subject: () => ({ projection: vectors.cameras.map((c) => ({ name: c.name, pictures: scatter.map((p) => { const q = projectAxonometric(subjectCamera(c), p); return rs([q.x, q.y, q.depth]); }) })) }),
      oracle: () => ({ projection: vectors.cameras.map((c) => { const k = threeCamera(c.azimuthDeg, c.elevationDeg); return { name: c.name, pictures: scatter.map((p) => { const q = k.picture(p); return rs([q.x, q.y, q.depth]); }) }; }) }),
    },
    "planar-cameras": {
      subject: () => ({
        projection: ([["elevation", 90], ["front", 0]] as const).map(([viewpoint, azimuthDeg]) => {
          const camera = axonometricCamera({ kind: "free", azimuthDeg, elevationDeg: 0 });
          return {
            viewpoint,
            pictures: scatter.map((p) => { const q = project(viewpoint, p); return rs([q.x, q.y]); }),
            axonometricEqualsPlanar: scatter.every((p) => { const a = project("axonometric", p, camera), b = project(viewpoint, p); return Math.abs(a.x - b.x) <= 1e-12 && Math.abs(a.y - b.y) <= 1e-12 && Math.abs(nearness("axonometric", p, camera) - nearness(viewpoint, p)) < 5e-13; }),
            looking: rs([CAMERAS[viewpoint].looking.x, CAMERAS[viewpoint].looking.y, CAMERAS[viewpoint].looking.z]),
            lookingEqualsAxonometric: [camera.looking.x, camera.looking.y, camera.looking.z].every((x, i) => Math.abs(x - [CAMERAS[viewpoint].looking.x, CAMERAS[viewpoint].looking.y, CAMERAS[viewpoint].looking.z][i]!) <= 1e-12),
          };
        }),
      }),
      oracle: () => ({
        projection: ([["elevation", 90], ["front", 0]] as const).map(([viewpoint, azimuthDeg]) => {
          const k = threeCamera(azimuthDeg, 0);
          return { viewpoint, pictures: scatter.map((p) => { const q = k.picture(p); return rs([q.x, q.y]); }), axonometricEqualsPlanar: true, looking: rs(k.toward.map((x) => -x)), lookingEqualsAxonometric: true };
        }),
      }),
    },
    "viewer-preset": {
      subject: () => {
        const preset = viewMatrix(viewerCamera("axonometric")) as number[];
        const spec = axonometricCamera({ kind: "isometric" });
        const eye = viewerCamera("axonometric");
        return {
          projection: {
            yaw: r(eye.yaw),
            pitch: r(eye.pitch),
            pictures: scatter.map((p) => { const n = [p.z, p.y, p.x]; return rs([spec.normalisation * (preset[0]! * n[0]! + preset[4]! * n[1]! + preset[8]! * n[2]!), spec.normalisation * (preset[1]! * n[0]! + preset[5]! * n[1]! + preset[9]! * n[2]!)]); }),
          },
        };
      },
      oracle: () => {
        const c = vectors.cameras.find((candidate) => candidate.name === "isometric")!;
        const k = ISO();
        return { projection: { yaw: r((-c.azimuthDeg * Math.PI) / 180), pitch: r((c.elevationDeg * Math.PI) / 180), pictures: scatter.map((p) => { const q = k.picture(p); return rs([q.x, q.y]); }) } };
      },
    },
    "camera-refusals": {
      subject: () => ({
        projection: REFUSED.map((spec) => {
          try { axonometricCamera(spec); return { refused: false, code: false, bilingual: false }; } catch (error) {
            const refusal = error as ModelRequestError;
            return { refused: true, code: /camera-/u.test(String(refusal.message)), bilingual: refusal.reason !== undefined && refusal.reason.en.length * refusal.reason.de.length > 0 };
          }
        }),
      }),
      oracle: () => ({
        projection: REFUSED.map((spec) => {
          const free = spec as { azimuthDeg: number; elevationDeg: number };
          const valid = Number.isFinite(free.azimuthDeg) && Number.isFinite(free.elevationDeg) && Math.abs(free.azimuthDeg) <= 180 && free.elevationDeg >= 0 && free.elevationDeg <= 75;
          return { refused: !valid, code: !valid, bilingual: !valid };
        }),
      }),
    },
  },
});
