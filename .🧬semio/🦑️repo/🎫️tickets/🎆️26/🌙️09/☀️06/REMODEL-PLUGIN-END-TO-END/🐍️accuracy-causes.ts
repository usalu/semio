/** 🧮️ Causes of the pose and sparse point error of an accuracy dump, measured outside the engine: observation noise against the ground truth
 * cameras, and an independent bundle adjustment (Schur complement, Levenberg-Marquardt, Huber) over variants of the engine's own
 * observations and of ideal ones.
 * Usage (repo root): bun <this file> <dump.json> */
import { readFileSync, writeFileSync } from "node:fs";
import { inflateSync } from "node:zlib";
import { eigs } from "mathjs";
import { Matrix3, Quaternion, Vector3 } from "three";

const subset = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any";
const assets = `${subset}/📚️examples/🛰️synthetic-orbit/🖼️assets`;
const truth = JSON.parse(readFileSync(`${assets}/🔮️ground-truth.json`, "utf8"));
const dump = JSON.parse(readFileSync(process.argv[2], "utf8"));

type Camera = { q: Quaternion; t: Vector3; k: number[]; frame: number };
type Observation = { camera: number; point: number; u: number; v: number; level: number };

const vec = (a: number[]) => new Vector3(a[0], a[1], a[2]);
const quat = (w: number[]) => new Quaternion(w[1], w[2], w[3], w[0]).normalize();
const sum = (list: number[]) => list.reduce((a, b) => a + b, 0);
const rms = (list: number[]) => Math.sqrt(sum(list.map((e) => e * e)) / Math.max(1, list.length));
const quantile = (values: number[], q: number) => [...values].sort((x, y) => x - y)[Math.round((values.length - 1) * q)] ?? Infinity;
const cubeDistance = (p: Vector3) => {
  const d = [Math.abs(p.x) - 1, Math.abs(p.y) - 1, Math.abs(p.z) - 1];
  return Math.max(...d) <= 0 ? -Math.max(...d) : Math.hypot(...d.map((x) => Math.max(0, x)));
};

/** 📐️ The octave of a keypoint position: a level-`k` pixel centre lies at `2^k - 0.5 - 1/2 (mod 2^k)` in the full image. */
const levelOf = (u: number, v: number) => {
  for (let k = 0; k < 8; k++) {
    const s = 2 ** k;
    if ([u, v].every((x) => Math.abs((((x - (s - 1) / 2) % s) + s) % s) < 1e-3)) return k;
  }
  return 0;
};

const lens = [-0.02, 0.005];
const project = (camera: Camera, p: Vector3): [number, number] => {
  const c = p.clone().applyQuaternion(camera.q).add(camera.t);
  const x = c.x / c.z, y = c.y / c.z, r2 = x * x + y * y;
  const [fx, fy, cx, cy, k1, k2] = camera.k;
  const radial = 1 + k1 * r2 + k2 * r2 * r2;
  return [fx * x * radial + cx, fy * y * radial + cy];
};
const centreOf = (camera: Camera) => camera.t.clone().negate().applyQuaternion(camera.q.clone().invert());
const rayOf = (camera: Camera, u: number, v: number) => {
  const [fx, fy, cx, cy, k1, k2] = camera.k;
  const xd = (u - cx) / fx, yd = (v - cy) / fy;
  let x = xd, y = yd;
  for (let i = 0; i < 20; i++) {
    const r2 = x * x + y * y, radial = 1 + k1 * r2 + k2 * r2 * r2;
    x = xd / radial;
    y = yd / radial;
  }
  return new Vector3(x, y, 1).normalize().applyQuaternion(camera.q.clone().invert());
};
const hitCube = (origin: Vector3, direction: Vector3): Vector3 | null => {
  let near = -Infinity, far = Infinity;
  for (let a = 0; a < 3; a++) {
    const o = origin.getComponent(a), d = direction.getComponent(a);
    const t0 = (-1 - o) / d, t1 = (1 - o) / d;
    near = Math.max(near, Math.min(t0, t1));
    far = Math.min(far, Math.max(t0, t1));
  }
  return near <= far && near > 0 ? origin.clone().addScaledVector(direction, near) : null;
};

const frames: number[] = dump.cameras.map((c: any) => c.frame);
/** 🎯️ The ground truth cameras in the engine's pixel convention, where the integer position is the pixel centre. */
const trueCameras = (offset: number): Camera[] =>
  frames.map((frame) => {
    const q = quat(truth.extrinsics[frame].rotationWxyzWorldToCamera);
    const t = vec(truth.extrinsics[frame].cameraCenterM).applyQuaternion(q).negate();
    return { frame, q, t, k: [272, 272, 160 - offset, 120 - offset, ...lens] };
  });

const solveDense = (matrix: Float64Array, rhs: Float64Array, n: number) => {
  for (let j = 0; j < n; j++) {
    let d = matrix[j * n + j];
    for (let k = 0; k < j; k++) d -= matrix[j * n + k] ** 2;
    const root = Math.sqrt(Math.max(d, 1e-12));
    matrix[j * n + j] = root;
    for (let i = j + 1; i < n; i++) {
      let s = matrix[i * n + j];
      for (let k = 0; k < j; k++) s -= matrix[i * n + k] * matrix[j * n + k];
      matrix[i * n + j] = s / root;
    }
  }
  const x = Float64Array.from(rhs);
  for (let i = 0; i < n; i++) {
    for (let k = 0; k < i; k++) x[i] -= matrix[i * n + k] * x[k];
    x[i] /= matrix[i * n + i];
  }
  for (let i = n - 1; i >= 0; i--) {
    for (let k = i + 1; k < n; k++) x[i] -= matrix[k * n + i] * x[k];
    x[i] /= matrix[i * n + i];
  }
  return x;
};

const perturb = (camera: Camera, d: ArrayLike<number>): Camera => {
  const w = new Vector3(d[0], d[1], d[2]);
  const turn = new Quaternion().setFromAxisAngle(w.clone().normalize(), w.length());
  return { ...camera, q: turn.multiply(camera.q.clone()).normalize(), t: camera.t.clone().add(new Vector3(d[3], d[4], d[5])) };
};

type Options = { huber: number; cauchy: number; weight: (o: Observation) => number; iterations: number };

/** 🔩️ Bundle adjustment with numerical Jacobians; camera 0 is fixed, the similarity gauge is removed by the alignment afterwards. */
const adjust = (start: Camera[], startPoints: Vector3[], observations: Observation[], options: Options) => {
  let cameras = start.map((c) => ({ ...c })), points = startPoints.map((p) => p.clone());
  const byPoint = new Map<number, Observation[]>();
  for (const o of observations) (byPoint.get(o.point) ?? byPoint.set(o.point, []).get(o.point)!).push(o);
  const residual = (c: Camera, p: Vector3, o: Observation) => {
    const [u, v] = project(c, p), w = options.weight(o);
    return [(u - o.u) * w, (v - o.v) * w];
  };
  const rho = (e: number) => (options.cauchy > 0 ? options.cauchy ** 2 * Math.log1p((e / options.cauchy) ** 2) : e <= options.huber ? e * e : 2 * options.huber * e - options.huber ** 2);
  const influence = (e: number) => (options.cauchy > 0 ? 1 / (1 + (e / options.cauchy) ** 2) : e <= options.huber ? 1 : options.huber / e);
  const cost = (cs: Camera[], ps: Vector3[]) => sum(observations.map((o) => rho(Math.hypot(...residual(cs[o.camera], ps[o.point], o)))));
  let lambda = 1e-3, current = cost(cameras, points), used = 0;
  const n = 6 * cameras.length, step = 1e-6;
  for (; used < options.iterations; used++) {
    const S = new Float64Array(n * n), g = new Float64Array(n);
    const blocks: { point: number; inverse: number[]; gb: Vector3; cross: [number, Float64Array][] }[] = [];
    for (const [point, list] of byPoint) {
      const V = new Float64Array(9), gb = new Float64Array(3), cross = new Map<number, Float64Array>();
      for (const o of list) {
        const c = cameras[o.camera], p = points[point], r = residual(c, p, o);
        const w = influence(Math.hypot(r[0], r[1]));
        const Jc = Array.from({ length: 6 }, (_, k) => {
          const d = [0, 0, 0, 0, 0, 0];
          d[k] = step;
          const s = residual(perturb(c, d), p, o);
          return [(s[0] - r[0]) / step, (s[1] - r[1]) / step];
        });
        const Jp = [0, 1, 2].map((k) => {
          const q = p.clone();
          q.setComponent(k, q.getComponent(k) + step);
          const s = residual(c, q, o);
          return [(s[0] - r[0]) / step, (s[1] - r[1]) / step];
        });
        for (let a = 0; a < 3; a++) {
          gb[a] -= w * (Jp[a][0] * r[0] + Jp[a][1] * r[1]);
          for (let b = 0; b < 3; b++) V[a * 3 + b] += w * (Jp[a][0] * Jp[b][0] + Jp[a][1] * Jp[b][1]);
        }
        const W = cross.get(o.camera) ?? cross.set(o.camera, new Float64Array(18)).get(o.camera)!;
        const base = 6 * o.camera;
        for (let a = 0; a < 6; a++) {
          g[base + a] -= w * (Jc[a][0] * r[0] + Jc[a][1] * r[1]);
          for (let b = 0; b < 6; b++) S[(base + a) * n + base + b] += w * (Jc[a][0] * Jc[b][0] + Jc[a][1] * Jc[b][1]);
          for (let b = 0; b < 3; b++) W[a * 3 + b] += w * (Jc[a][0] * Jp[b][0] + Jc[a][1] * Jp[b][1]);
        }
      }
      for (let a = 0; a < 3; a++) V[a * 3 + a] *= 1 + lambda;
      const inverse = new Matrix3().set(V[0], V[1], V[2], V[3], V[4], V[5], V[6], V[7], V[8]).invert().transpose().toArray();
      blocks.push({ point, inverse, gb: new Vector3(gb[0], gb[1], gb[2]), cross: [...cross] });
    }
    for (let i = 0; i < n; i++) S[i * n + i] *= 1 + lambda;
    for (const { inverse, gb, cross } of blocks) {
      const products = cross.map(([camera, W]) => {
        const Y = new Float64Array(18);
        for (let a = 0; a < 6; a++) for (let b = 0; b < 3; b++) Y[a * 3 + b] = W[a * 3] * inverse[b] + W[a * 3 + 1] * inverse[3 + b] + W[a * 3 + 2] * inverse[6 + b];
        return [camera, Y] as const;
      });
      for (const [i, Y] of products) {
        for (let a = 0; a < 6; a++) g[6 * i + a] -= Y[a * 3] * gb.x + Y[a * 3 + 1] * gb.y + Y[a * 3 + 2] * gb.z;
        for (const [j, W] of cross)
          for (let a = 0; a < 6; a++) for (let b = 0; b < 6; b++) S[(6 * i + a) * n + 6 * j + b] -= Y[a * 3] * W[b * 3] + Y[a * 3 + 1] * W[b * 3 + 1] + Y[a * 3 + 2] * W[b * 3 + 2];
      }
    }
    for (let a = 0; a < 6; a++) {
      for (let k = 0; k < n; k++) S[a * n + k] = S[k * n + a] = 0;
      S[a * n + a] = 1;
      g[a] = 0;
    }
    const dc = solveDense(S, g, n);
    const nextCameras = cameras.map((c, i) => perturb(c, dc.subarray(6 * i, 6 * i + 6)));
    const nextPoints = points.map((p) => p.clone());
    for (const { point, inverse, gb, cross } of blocks) {
      const r = [gb.x, gb.y, gb.z];
      for (const [camera, W] of cross) for (let b = 0; b < 3; b++) for (let a = 0; a < 6; a++) r[b] -= W[a * 3 + b] * dc[6 * camera + a];
      nextPoints[point].add(new Vector3(...[0, 1, 2].map((a) => inverse[a * 3] * r[0] + inverse[a * 3 + 1] * r[1] + inverse[a * 3 + 2] * r[2])));
    }
    const next = cost(nextCameras, nextPoints);
    if (next < current) {
      const gain = (current - next) / current;
      cameras = nextCameras;
      points = nextPoints;
      current = next;
      lambda = Math.max(lambda / 10, 1e-7);
      if (gain < 1e-7) break;
    } else {
      lambda *= 10;
      if (lambda > 1e7) break;
    }
  }
  const errors = observations.map((o) => Math.hypot(...((p) => [p[0] - o.u, p[1] - o.v])(project(cameras[o.camera], points[o.point]))));
  return { cameras, points, iterations: used, reprojection: rms(errors) };
};

/** 📏️ Pose and point errors after the similarity alignment of the camera centres. */
const score = (cameras: Camera[], points: Vector3[], used: number[]) => {
  const reference = trueCameras(0);
  const centres = cameras.map(centreOf), expected = reference.map(centreOf);
  const mean = (list: Vector3[]) => list.reduce((s, v) => s.add(v), new Vector3()).divideScalar(list.length);
  const from = mean(centres), to = mean(expected);
  const a = centres.map((v) => v.clone().sub(from)), b = expected.map((v) => v.clone().sub(to));
  const [[xx, xy, xz], [yx, yy, yz], [zx, zy, zz]] = [0, 1, 2].map((i) => [0, 1, 2].map((j) => sum(a.map((v, k) => v.getComponent(i) * b[k].getComponent(j)))));
  const horn = [[xx + yy + zz, yz - zy, zx - xz, xy - yx], [yz - zy, xx - yy - zz, xy + yx, zx + xz], [zx - xz, xy + yx, -xx + yy - zz, yz + zy], [xy - yx, zx + xz, yz + zy, -xx - yy + zz]];
  const eigen = eigs(horn).eigenvectors.reduce((best, next) => (Number(next.value) > Number(best.value) ? next : best));
  const rotation = quat((eigen.vector as any).valueOf());
  const scale = sum(a.map((v, k) => v.clone().applyQuaternion(rotation).dot(b[k]))) / sum(a.map((v) => v.lengthSq()));
  const align = (p: Vector3) => p.clone().sub(from).applyQuaternion(rotation).multiplyScalar(scale).add(to);
  const turns = cameras.map((c, i) => reference[i].q.clone().multiply(rotation.clone().multiply(c.q.clone().invert())));
  const angles = turns.map((d) => (2 * Math.acos(Math.min(1, Math.abs(d.w))) * 180) / Math.PI);
  const bias = turns.reduce((s, d) => s.add(new Vector3(d.x, d.y, d.z).multiplyScalar(((d.w < 0 ? -2 : 2) * 180) / Math.PI)), new Vector3()).divideScalar(turns.length);
  const distances = used.map((i) => cubeDistance(align(points[i])));
  return { rotationMedian: quantile(angles, 0.5), rotationMax: Math.max(...angles), centreRmse: rms(centres.map((v, i) => align(v).distanceTo(expected[i]))), median: quantile(distances, 0.5), p90: quantile(distances, 0.9), bias };
};

const engineCameras: Camera[] = dump.cameras.map((c: any) => ({ frame: c.frame, q: quat(c.rotationWxyzWorldToCamera), t: vec(c.translation), k: c.intrinsics }));
const enginePoints: Vector3[] = dump.points.map(vec);
const observations: Observation[] = dump.observations.map(([camera, point, u, v]: number[]) => ({ camera, point, u, v, level: levelOf(u, v) }));
const tracks = new Map<number, Observation[]>();
for (const o of observations) (tracks.get(o.point) ?? tracks.set(o.point, []).get(o.point)!).push(o);
console.log(`engine intrinsics [fx fy cx cy k1 k2] = ${engineCameras[0].k.map((x) => +x.toFixed(5))}`);
console.log(`${engineCameras.length} cameras, ${enginePoints.length} points, ${observations.length} observations`);
const histogram = (key: (list: Observation[]) => string) => {
  const h: Record<string, number> = {};
  for (const list of tracks.values()) h[key(list)] = (h[key(list)] ?? 0) + 1;
  return JSON.stringify(h);
};
console.log(`track lengths ${histogram((l) => String(Math.min(l.length, 8)))}`);

const truthCameras = trueCameras(0.5);
/** ⚖️ Each track triangulated with the ground truth cameras: the residual is the noise of its observations, free of pose error. */
const triangulate = (list: Observation[], cameras: Camera[]) => {
  const A = new Matrix3().set(0, 0, 0, 0, 0, 0, 0, 0, 0), b = new Vector3();
  let angle = 0;
  const rays = list.map((o) => rayOf(cameras[o.camera], o.u, o.v));
  list.forEach((o, i) => {
    const d = rays[i], c = centreOf(cameras[o.camera]);
    const P = [1 - d.x * d.x, -d.x * d.y, -d.x * d.z, -d.x * d.y, 1 - d.y * d.y, -d.y * d.z, -d.x * d.z, -d.y * d.z, 1 - d.z * d.z];
    A.elements.forEach((_, k) => (A.elements[k] += P[k]));
    b.add(c.clone().applyMatrix3(new Matrix3().set(P[0], P[1], P[2], P[3], P[4], P[5], P[6], P[7], P[8])));
    for (const e of rays) angle = Math.max(angle, (d.angleTo(e) * 180) / Math.PI);
  });
  return { point: b.applyMatrix3(A.invert()), angle };
};
const noise = new Map<Observation, number>(), angles = new Map<number, number>(), surface = new Map<number, number>();
for (const [point, list] of tracks) {
  const { point: p, angle } = triangulate(list, truthCameras);
  angles.set(point, angle);
  surface.set(point, cubeDistance(p));
  for (const o of list) noise.set(o, Math.hypot(...((q) => [q[0] - o.u, q[1] - o.v])(project(truthCameras[o.camera], p))));
}
const report = (label: string, list: Observation[]) => {
  const e = list.map((o) => noise.get(o)!), inliers = e.filter((x) => x <= 2);
  console.log(`${label.padEnd(26)} n ${String(list.length).padStart(6)}  median ${quantile(e, 0.5).toFixed(3)}  rms(<=2px) ${rms(inliers).toFixed(3)}  >1px ${((100 * e.filter((x) => x > 1).length) / e.length).toFixed(1)}%  >2px ${((100 * (e.length - inliers.length)) / e.length).toFixed(1)}%`);
};
console.log("\n== observation noise under the ground truth cameras (px)");
report("all", observations);
for (let k = 0; k < 8; k++) if (observations.some((o) => o.level === k)) report(`octave ${k}`, observations.filter((o) => o.level === k));
for (const n of [2, 3, 4]) report(`track length ${n}${n === 4 ? "+" : ""}`, observations.filter((o) => (n === 4 ? tracks.get(o.point)!.length >= 4 : tracks.get(o.point)!.length === n)));
console.log(`tracks with max ray angle < 2 deg: ${[...angles.values()].filter((a) => a < 2).length}, < 5 deg: ${[...angles.values()].filter((a) => a < 5).length}`);
console.log(`true-camera triangulation surface distance median ${quantile([...surface.values()], 0.5).toFixed(4)} p90 ${quantile([...surface.values()], 0.9).toFixed(4)} (bounds 0.011 / 0.033)`);

const run = (label: string, list: Observation[], options: Partial<Options> = {}, cameras: Camera[] = engineCameras, points: Vector3[] = enginePoints) => {
  const counts = new Map<number, number>();
  for (const o of list) counts.set(o.point, (counts.get(o.point) ?? 0) + 1);
  const kept = list.filter((o) => counts.get(o.point)! >= 2);
  const used = [...new Set(kept.map((o) => o.point))];
  const out = adjust(cameras, points, kept, { huber: 2, cauchy: 0, weight: () => 1, iterations: 60, ...options });
  const s = score(out.cameras, out.points, used);
  const result = { ...out, kept, score: s };
  console.log(`${label.padEnd(46)} obs ${String(kept.length).padStart(5)} it ${String(out.iterations).padStart(2)} reproj ${out.reprojection.toFixed(3)} | rot med ${s.rotationMedian.toFixed(3)} max ${s.rotationMax.toFixed(3)} | centre ${s.centreRmse.toFixed(4)} | surface med ${s.median.toFixed(4)} p90 ${s.p90.toFixed(4)} | mean turn ${s.bias.toArray().map((x) => x.toFixed(3))}`);
  return result;
};
console.log("\n== engine solution as dumped");
const dumped = score(engineCameras, enginePoints, [...tracks.keys()]);
console.log(`rot med ${dumped.rotationMedian.toFixed(3)} max ${dumped.rotationMax.toFixed(3)} | centre ${dumped.centreRmse.toFixed(4)} | surface med ${dumped.median.toFixed(4)} p90 ${dumped.p90.toFixed(4)} | mean turn (camera frame, deg) ${dumped.bias.toArray().map((x) => x.toFixed(3))}`);

const offsetCameras = (cameras: Camera[]) => cameras.map((c) => ({ ...c, k: [c.k[0], c.k[1], c.k[2] - 0.5, c.k[3] - 0.5, c.k[4], c.k[5]] }));
const inlier = (limit: number) => observations.filter((o) => noise.get(o)! <= limit);
console.log("\n== independent bundle adjustment from the engine solution, on the engine's observations");
run("A  as the engine (huber 2)", observations);
run("B  huber 0.5", observations, { huber: 0.5 });
run("C  weight 2^-octave", observations, { weight: (o) => 2 ** -o.level });
run("D  drop tracks of length 2", observations.filter((o) => tracks.get(o.point)!.length >= 3));
run("E  drop tracks below 5 deg", observations.filter((o) => angles.get(o.point)! >= 5));
run("F  drop observations > 2 px from truth", inlier(2));
run("G  drop observations > 1 px from truth", inlier(1));
run("H  octave 0 only", observations.filter((o) => o.level === 0));
run("I  principal point 159.5/119.5", observations, {}, offsetCameras(engineCameras));
run("J  I + weight 2^-octave + huber 1", observations, { huber: 1, weight: (o) => 2 ** -o.level }, offsetCameras(engineCameras));

/** 🎲️ Deterministic normal deviates (splitmix-seeded Box-Muller). */
let state = 0x5eedn;
const uniform = () => {
  state = (state + 0x9e3779b97f4a7c15n) & 0xffffffffffffffffn;
  let z = state;
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & 0xffffffffffffffffn;
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & 0xffffffffffffffffn;
  return Number((z ^ (z >> 31n)) >> 11n) / 2 ** 53;
};
const gauss = () => Math.sqrt(-2 * Math.log(1 - uniform())) * Math.cos(2 * Math.PI * uniform());
const truePoints = enginePoints.map((_, i) => {
  const list = tracks.get(i);
  if (!list) return new Vector3();
  const hits = list.map((o) => hitCube(centreOf(truthCameras[o.camera]), rayOf(truthCameras[o.camera], o.u, o.v))).filter((h): h is Vector3 => h !== null);
  return hits[0] ?? triangulate(list, truthCameras).point;
});
const ideal = (position: (u: number, v: number, o: Observation) => [number, number]) =>
  observations.map((o) => {
    const [u, v] = project(truthCameras[o.camera], truePoints[o.point]);
    const [a, b] = position(u, v, o);
    return { ...o, u: a, v: b };
  });
const snap = (x: number, k: number) => Math.round((x - (2 ** k - 1) / 2) / 2 ** k) * 2 ** k + (2 ** k - 1) / 2;
console.log("\n== reachability: the engine's track structure with ideal observations (truth convention cx 159.5)");
run("K  exact", ideal((u, v) => [u, v]), {}, truthCameras, truePoints);
run("L  exact, engine principal point 160/120", ideal((u, v) => [u, v]), {}, offsetCameras(truthCameras).map((c) => ({ ...c, k: [272, 272, 160, 120, ...lens] })), truePoints);
run("M  integer positions on the octave grid", ideal((u, v, o) => [snap(u, o.level), snap(v, o.level)]), {}, truthCameras, truePoints);
run("N  integer positions on the level-0 grid", ideal((u, v) => [Math.round(u), Math.round(v)]), {}, truthCameras, truePoints);
for (const sigma of [0.1, 0.25, 0.5]) run(`O  gaussian ${sigma} px`, ideal((u, v) => [u + sigma * gauss(), v + sigma * gauss()]), {}, truthCameras, truePoints);

/** 🖼️ Luma of one committed frame (8-bit RGB or RGBA PNG). */
const luma = (frame: number) => {
  const file = readFileSync(`${assets}/🎞️frame-${String(frame).padStart(2, "0")}.png`);
  const width = file.readUInt32BE(16), height = file.readUInt32BE(20), channels = file[25] === 6 ? 4 : file[25] === 2 ? 3 : 1;
  const chunks: Buffer[] = [];
  for (let at = 8; at < file.length; at += 12 + file.readUInt32BE(at)) if (file.toString("latin1", at + 4, at + 8) === "IDAT") chunks.push(file.subarray(at + 8, at + 8 + file.readUInt32BE(at)));
  const raw = inflateSync(Buffer.concat(chunks)), stride = width * channels, pixels = new Uint8Array(stride * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x++) {
      const a = x >= channels ? pixels[y * stride + x - channels] : 0, b = y ? pixels[(y - 1) * stride + x] : 0, c = y && x >= channels ? pixels[(y - 1) * stride + x - channels] : 0;
      const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
      const prediction = [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][filter];
      pixels[y * stride + x] = raw[y * (stride + 1) + 1 + x] + prediction;
    }
  }
  const grey = new Float64Array(width * height);
  for (let i = 0; i < grey.length; i++) grey[i] = channels === 1 ? pixels[i] : 0.299 * pixels[i * channels] + 0.587 * pixels[i * channels + 1] + 0.114 * pixels[i * channels + 2];
  return { width, height, grey };
};
const images = frames.map(luma);
/** 🎯️ Förstner / `cornerSubPix` refinement: the point every window gradient is orthogonal to; moves beyond `reach` are rejected. */
const refine = (image: ReturnType<typeof luma>, u: number, v: number, radius: number, reach: number): [number, number] => {
  const { width, height, grey } = image;
  const at = (x: number, y: number) => {
    const x0 = Math.max(0, Math.min(width - 2, Math.floor(x))), y0 = Math.max(0, Math.min(height - 2, Math.floor(y)));
    const ax = x - x0, ay = y - y0, i = y0 * width + x0;
    return (grey[i] * (1 - ax) + grey[i + 1] * ax) * (1 - ay) + (grey[i + width] * (1 - ax) + grey[i + width + 1] * ax) * ay;
  };
  let x = u, y = v;
  for (let iteration = 0; iteration < 10; iteration++) {
    let xx = 0, xy = 0, yy = 0, bx = 0, by = 0;
    for (let dy = -radius; dy <= radius; dy++)
      for (let dx = -radius; dx <= radius; dx++) {
        const w = Math.exp(-(dx * dx + dy * dy) / (0.5 * radius * radius + 1));
        const gx = (at(x + dx + 1, y + dy) - at(x + dx - 1, y + dy)) / 2, gy = (at(x + dx, y + dy + 1) - at(x + dx, y + dy - 1)) / 2;
        xx += w * gx * gx;
        xy += w * gx * gy;
        yy += w * gy * gy;
        bx += w * (gx * gx * dx + gx * gy * dy);
        by += w * (gx * gy * dx + gy * gy * dy);
      }
    const det = xx * yy - xy * xy;
    if (det < 1e-6 * (xx + yy) ** 2 || det === 0) return [u, v];
    const sx = (yy * bx - xy * by) / det, sy = (xx * by - xy * bx) / det;
    x += sx;
    y += sy;
    if (Math.hypot(x - u, y - v) > reach) return [u, v];
    if (Math.hypot(sx, sy) < 0.01) break;
  }
  return [x, y];
};
console.log("\n== subpixel refinement of the engine's own observations (cornerSubPix on the committed frames)");
for (const radius of [2, 3, 5]) {
  const refined = observations.map((o) => {
    const [u, v] = refine(images[o.camera], o.u, o.v, radius, 1.5 * 2 ** o.level);
    return { ...o, u, v };
  });
  const before = new Map(noise);
  const index = new Map(observations.map((o, i) => [o, i]));
  for (const list of tracks.values()) {
    const moved = list.map((o) => refined[index.get(o)!]);
    const { point: p } = triangulate(moved, truthCameras);
    for (const o of moved) noise.set(o, Math.hypot(...((q) => [q[0] - o.u, q[1] - o.v])(project(truthCameras[o.camera], p))));
  }
  report(`noise after radius ${radius}`, refined);
  run(`P  refined r=${radius}`, refined);
  run(`Q  refined r=${radius} + principal point`, refined, {}, offsetCameras(engineCameras));
  run(`R  refined r=${radius} + pp + inliers <= 1 px`, refined.filter((o) => noise.get(o)! <= 1), {}, offsetCameras(engineCameras));
  noise.clear();
  for (const [o, e] of before) noise.set(o, e);
}

console.log("\n== initialisation, robust kernel and pruning by own residuals (no ground truth)");
run("S  as A, started at the ground truth", observations, { iterations: 200 }, truthCameras, truePoints);
run("T  as A, 200 iterations", observations, { iterations: 200 });
run("U  cauchy 1", observations, { cauchy: 1, iterations: 200 });
run("V  cauchy 0.5", observations, { cauchy: 0.5, iterations: 200 });
const pruned = (label: string, list: Observation[], cameras: Camera[]) => {
  let kept = list, out = run(`${label} round 0`, kept, {}, cameras);
  for (const limit of [3, 1.5, 1]) {
    kept = out.kept.filter((o) => Math.hypot(...((q) => [q[0] - o.u, q[1] - o.v])(project(out.cameras[o.camera], out.points[o.point]))) <= limit);
    out = run(`${label} pruned > ${limit} px`, kept, { iterations: 100 }, out.cameras, out.points);
  }
};
pruned("W ", observations, engineCameras);
pruned("X  pp", observations, offsetCameras(engineCameras));

/** 🪟️ Affine Lucas-Kanade with gain and bias: moves an observation to where the patch of the reference observation of its track reappears. */
const sample = (image: ReturnType<typeof luma>, x: number, y: number) => {
  const { width, height, grey } = image;
  const x0 = Math.max(0, Math.min(width - 2, Math.floor(x))), y0 = Math.max(0, Math.min(height - 2, Math.floor(y)));
  const ax = x - x0, ay = y - y0, i = y0 * width + x0;
  return (grey[i] * (1 - ax) + grey[i + 1] * ax) * (1 - ay) + (grey[i + width] * (1 - ax) + grey[i + width + 1] * ax) * ay;
};
const align = (reference: Observation, target: Observation, radius: number): [number, number] | null => {
  const from = images[reference.camera], to = images[target.camera];
  const p = [1, 0, 0, 1, 0, 0, 1, 0];
  for (let iteration = 0; iteration < 30; iteration++) {
    const H = new Float64Array(64), g = new Float64Array(8);
    for (let dy = -radius; dy <= radius; dy++)
      for (let dx = -radius; dx <= radius; dx++) {
        const x = target.u + p[0] * dx + p[1] * dy + p[4], y = target.v + p[2] * dx + p[3] * dy + p[5];
        const value = sample(to, x, y), model = p[6] * sample(from, reference.u + dx, reference.v + dy) + p[7];
        const gx = (sample(to, x + 0.5, y) - sample(to, x - 0.5, y)), gy = (sample(to, x, y + 0.5) - sample(to, x, y - 0.5));
        const J = [gx * dx, gx * dy, gy * dx, gy * dy, gx, gy, -sample(from, reference.u + dx, reference.v + dy), -1];
        const r = value - model;
        for (let a = 0; a < 8; a++) {
          g[a] -= J[a] * r;
          for (let b = 0; b < 8; b++) H[a * 8 + b] += J[a] * J[b];
        }
      }
    for (let a = 0; a < 8; a++) H[a * 8 + a] += 1e-3 * H[a * 8 + a] + 1e-6;
    const step = solveDense(H, g, 8);
    step.forEach((d, i) => (p[i] += d));
    if (Math.hypot(p[4], p[5]) > 2.5 * 2 ** target.level) return null;
    if (Math.hypot(step[4], step[5]) < 0.01) break;
  }
  const shape = p[0] * p[3] - p[1] * p[2];
  return shape > 0.3 && shape < 3 ? [target.u + p[4], target.v + p[5]] : null;
};
console.log("\n== photometric track refinement (affine patch alignment to the track's middle observation)");
for (const radius of [4, 7, 11]) {
  const moved = new Map<Observation, Observation>();
  let rejected = 0;
  for (const list of tracks.values()) {
    const ordered = [...list].sort((a, b) => a.camera - b.camera), reference = ordered[ordered.length >> 1];
    for (const o of ordered) {
      const at = o === reference ? [o.u, o.v] : align(reference, o, radius);
      if (at) moved.set(o, { ...o, u: at[0], v: at[1] });
      else rejected += 1;
    }
  }
  const before = new Map(noise);
  for (const list of tracks.values()) {
    const kept = list.map((o) => moved.get(o)).filter((o): o is Observation => o !== undefined);
    if (kept.length < 2) continue;
    const { point: p } = triangulate(kept, truthCameras);
    for (const o of kept) noise.set(o, Math.hypot(...((q) => [q[0] - o.u, q[1] - o.v])(project(truthCameras[o.camera], p))));
  }
  const refined = [...moved.values()].filter((o) => noise.has(o));
  console.log(`radius ${radius}: ${rejected} observations rejected by the alignment`);
  report(`noise after alignment ${radius}`, refined);
  pruned(`Y  aligned r=${radius}`, refined, engineCameras);
  pruned(`Z  aligned r=${radius} + pp`, refined, offsetCameras(engineCameras));
  run(`Z2 aligned r=${radius} + pp + cauchy 0.5`, refined, { cauchy: 0.5, iterations: 200 }, offsetCameras(engineCameras));
  run(`Z3 aligned r=${radius} + pp + truth inliers <= 1 px`, refined.filter((o) => noise.get(o)! <= 1), { iterations: 200 }, offsetCameras(engineCameras));
  if (process.argv[3] && radius === 7) writeFileSync(process.argv[3], JSON.stringify(refined));
  noise.clear();
  for (const [o, e] of before) noise.set(o, e);
}

/** 🧪️ The engine stage's policy: rejected observations keep their position; optional window scale by the reference octave and correlation gate. */
const coarse = images.map((image) => {
  const levels = [image];
  for (let k = 1; k < 5; k++) {
    const from = levels[k - 1], width = Math.ceil(from.width / 2), height = Math.ceil(from.height / 2), grey = new Float64Array(width * height);
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++) {
        const x1 = Math.min(2 * x + 1, from.width - 1), y1 = Math.min(2 * y + 1, from.height - 1);
        grey[y * width + x] = (from.grey[2 * y * from.width + 2 * x] + from.grey[2 * y * from.width + x1] + from.grey[y1 * from.width + 2 * x] + from.grey[y1 * from.width + x1]) / 4;
      }
    levels.push({ width, height, grey });
  }
  return levels;
});
const gated = (reference: Observation, target: Observation, level: number, minimum: number): [number, number] | null => {
  const radius = 11, s = 2 ** level, from = coarse[reference.camera][level], to = coarse[target.camera][level];
  const down = (x: number) => (x + 0.5) / s - 0.5;
  const ru = down(reference.u), rv = down(reference.v), tu = down(target.u), tv = down(target.v);
  const patch: number[] = [];
  for (let dy = -radius; dy <= radius; dy++) for (let dx = -radius; dx <= radius; dx++) patch.push(sample(from, ru + dx, rv + dy));
  const p = [1, 0, 0, 1, 0, 0, 1, 0];
  for (let iteration = 0; iteration < 30; iteration++) {
    const H = new Float64Array(64), g = new Float64Array(8);
    let i = 0;
    for (let dy = -radius; dy <= radius; dy++)
      for (let dx = -radius; dx <= radius; dx++, i++) {
        const x = tu + p[0] * dx + p[1] * dy + p[4], y = tv + p[2] * dx + p[3] * dy + p[5];
        const gx = sample(to, x + 0.5, y) - sample(to, x - 0.5, y), gy = sample(to, x, y + 0.5) - sample(to, x, y - 0.5);
        const J = [gx * dx, gx * dy, gy * dx, gy * dy, gx, gy, -patch[i], -1];
        const r = sample(to, x, y) - p[6] * patch[i] - p[7];
        for (let a = 0; a < 8; a++) {
          g[a] -= J[a] * r;
          for (let b = 0; b < 8; b++) H[a * 8 + b] += J[a] * J[b];
        }
      }
    for (let a = 0; a < 8; a++) H[a * 8 + a] += 1e-3 * H[a * 8 + a] + 1e-6;
    const step = solveDense(H, g, 8);
    step.forEach((d, j) => (p[j] += d));
    if (Math.hypot(p[4], p[5]) * s > 2.5 * 2 ** target.level) return null;
    if (Math.hypot(step[4], step[5]) < 0.01) break;
  }
  const shape = p[0] * p[3] - p[1] * p[2];
  if (!(shape > 0.3 && shape < 3)) return null;
  const values: number[] = [];
  for (let dy = -radius; dy <= radius; dy++) for (let dx = -radius; dx <= radius; dx++) values.push(sample(to, tu + p[0] * dx + p[1] * dy + p[4], tv + p[2] * dx + p[3] * dy + p[5]));
  const ma = sum(patch) / patch.length, mb = sum(values) / values.length;
  const cross = sum(patch.map((a, i) => (a - ma) * (values[i] - mb))), na = sum(patch.map((a) => (a - ma) ** 2)), nb = sum(values.map((b) => (b - mb) ** 2));
  if (!(cross / Math.sqrt(na * nb) >= minimum)) return null;
  return [target.u + p[4] * s, target.v + p[5] * s];
};
console.log("\n== stage policy (keep rejected)");
for (const [name, scaled, minimum] of [["base level, no gate", false, -1], ["base level, zncc 0.8", false, 0.8], ["base level, zncc 0.9", false, 0.9], ["reference octave, no gate", true, -1], ["reference octave, zncc 0.8", true, 0.8]] as const) {
  let rejected = 0;
  const index = new Map<Observation, Observation>();
  for (const list of tracks.values()) {
    const ordered = [...list].sort((a, b) => a.camera - b.camera), reference = ordered[ordered.length >> 1];
    for (const o of ordered) {
      const at = o === reference ? null : gated(reference, o, scaled ? reference.level : 0, minimum);
      if (at) index.set(o, { ...o, u: at[0], v: at[1] });
      else {
        if (o !== reference) rejected += 1;
        index.set(o, o);
      }
    }
  }
  const moved = observations.map((o) => index.get(o)!);
  console.log(`${name}: ${rejected} kept unaligned`);
  run(`   huber 2`, moved);
  run(`   cauchy 0.5 + pp`, moved, { cauchy: 0.5, iterations: 200 }, offsetCameras(engineCameras));
}
