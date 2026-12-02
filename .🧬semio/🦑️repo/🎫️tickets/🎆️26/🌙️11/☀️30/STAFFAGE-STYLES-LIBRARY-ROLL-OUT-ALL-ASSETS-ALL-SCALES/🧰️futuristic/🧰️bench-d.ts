/** 🧰️ Three more hand tools on the bench of worker b (worker d), for parts that are chamfered in every view: `shell` (a faceted shell about the axis of its bone, flattened sideways: chamfered in elevation and front, an octagon in plan and in the body), `wall` (a profile across the bone pushed along its normal: chamfered from ahead) and `post` (a section pushed along the bone: chamfered from above).
 * @see ./🧰️bench-b.ts
 */
import { box } from "./🧰️bench-b.ts";
import type { Options, Sheet, V, Z } from "./🧰️bench-b.ts";

const DARKER: Record<string, string> = { "hull-lift": "hull", hull: "hull-deep" };
const ROLES: Record<string, string> = { "hull-deep": "body", hull: "body", "hull-lift": "body", visor: "glazing", holo: "glazing", cyan: "detail", magenta: "detail", glow: "detail" };
const VIEWS = ["elevation", "front", "plan"] as const;
const r4 = (n: number) => Math.round(n * 10000) / 10000 + 0;
const zs = (z: Z): readonly [number, number, number] => (typeof z === "number" ? [z, z, z] : z);
type Draw = (view: string, bone: string, id: string, swatch: string, z: number, role: string, filled: boolean, geometry: Record<string, unknown>, extra?: Record<string, unknown>) => void;
const pen = (s: Sheet): Draw => (...args) => (s as unknown as { draw: Draw }).draw(...args);
const tone = (swatch: string, view: string, o: Options) => (o.far === true && view === "elevation" ? (DARKER[swatch] ?? swatch) : swatch);

/** ⯃️ An octagon about `(cv, cw)` with the half widths `rv` and `rw` and 45° chamfers. */
export const oct = (cv: number, cw: number, rv: number, rw: number): V[] => box(cv - rv, cw - rw, cv + rv, cw + rw, Math.min(rv, rw) * 0.5858);

/** 🛡️ A faceted shell about the axis of its bone or a parallel through `at` = (v, w): `profile` is (u, half depth) from joint to tip, `ls` the half width over the half depth. Elevation and front show the turned profile, the plan the widest octagon, the body one tapered octagonal ring per step. */
export function shell(s: Sheet, bone: string, id: string, swatch: string, z: Z, profile: readonly V[], o: Options & { readonly ls?: number; readonly at?: V } = {}): Sheet {
  const ls = o.ls ?? 1, [cv, cw] = o.at ?? [0, 0];
  const { m } = s.atelier.frame(bone);
  const [u, v] = m;
  const slide = cv === 0 ? 0 : (cv * v[1]) / u[1];
  const role = o.role ?? ROLES[swatch]!;
  const first = profile[0]!, last = profile[profile.length - 1]!;
  const half = [[first[0], cv], ...profile.map(([a, b]) => [a, cv + b]), [last[0], cv]].map(([a, b]) => [r4(a!), r4(b!)]);
  const solid = { kind: "revolved", axisBone: bone, axis: "u", axisX: r4(cv * v[0] - slide * u[0]), axisZ: r4(cw), mirror: true, ...(ls === 1 ? {} : { lateralScale: ls }) };
  const big = Math.max(...profile.map((p) => p[1]));
  const [ze, zf, zp] = zs(z);
  pen(s)("elevation", bone, id, tone(swatch, "elevation", o), ze, role, true, { kind: "poly", points: half, closed: true }, { solid });
  pen(s)("front", bone, id, swatch, zf, role, true, { kind: "poly", points: half, closed: true }, { solid });
  pen(s)("plan", bone, id, swatch, zp, role, true, { kind: "poly", points: oct(cv, cw, big, big * ls).map(([a, b]) => [r4(a), r4(b)]), closed: true }, { solid: { kind: "extruded", sweep: "u", z0: r4(first[0]), z1: r4(last[0]) } });
  const { ls: _l, at: _a, far: _f, ...rest } = o;
  let n = 0;
  for (let i = 0; i + 1 < profile.length; i++) {
    const [u0, a] = profile[i]!, [u1, b] = profile[i + 1]!;
    if (!(u1 > u0)) continue;
    const r = Math.max(a, b);
    s.bound(bone, n === 0 ? id : `${id}-${n}`, swatch, "yz", oct(cv, cw, r, r * ls), u0, u1, { ...rest, ...(a === b ? {} : { taper: [r4(a / r), r4(b / r)] as const }) });
    n += 1;
  }
  return s;
}

/** 🧱️ A plate cut across its bone, `profile` (u along the bone, w lateral), pushed along the bone normal from `v0` to `v1`: chamfered from ahead, a rectangle from the side and from above. */
export function wall(s: Sheet, bone: string, id: string, swatch: string, z: Z, profile: readonly V[], v0: number, v1: number, o: Options = {}): Sheet {
  const role = o.role ?? ROLES[swatch]!;
  const points = profile.map(([a, b]) => [r4(a), r4(b)]);
  const [lo, hi] = [Math.min(v0, v1), Math.max(v0, v1)];
  VIEWS.forEach((view, i) => pen(s)(view, bone, id, tone(swatch, view, o), zs(z)[i]!, role, true, { kind: "poly", points, closed: true }, { solid: { kind: "extruded", sweep: "v", z0: r4(lo), z1: r4(hi) } }));
  const { far: _f, ...rest } = o;
  return s.bound(bone, id, swatch, "zx", profile.map(([a, b]) => [b, a] as V), lo, hi, rest);
}

/** 📏️ A prism along its bone: the section (v normal, w lateral) pushed from `u0` to `u1`: chamfered from above (or from ahead on a level bone). */
export function post(s: Sheet, bone: string, id: string, swatch: string, z: Z, section: readonly V[], u0: number, u1: number, o: Options = {}): Sheet {
  const role = o.role ?? ROLES[swatch]!;
  const points = section.map(([a, b]) => [r4(a), r4(b)]);
  VIEWS.forEach((view, i) => pen(s)(view, bone, id, tone(swatch, view, o), zs(z)[i]!, role, true, { kind: "poly", points, closed: true }, { solid: { kind: "extruded", sweep: "u", z0: r4(u0), z1: r4(u1) } }));
  const { far: _f, ...rest } = o;
  return s.bound(bone, id, swatch, "yz", section, u0, u1, rest);
}
