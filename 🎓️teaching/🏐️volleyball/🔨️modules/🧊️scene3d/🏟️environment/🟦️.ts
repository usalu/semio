/** 🏟️ The surroundings of the court: a sports hall (floor beyond the free zone, panelled walls, ceiling with light panels, bleachers along both sides) and a beach (sand ground, wet shore, sea, sky dome), each as two cheap vertex-coloured meshes (two draw calls), plus the light and backdrop that go with them.
 *
 * Walls, ceiling and dome face inwards and are culled from behind, so a camera outside the hall (the top view, the broadcast view) looks straight through them. Colours are linear (see `linear`); nothing here moves, so reduced motion changes nothing. High contrast drops everything but the floor.
 * @see ../🟦️.ts — where the environment meets the library
 * @see ../🧱️geometry/🟦️.ts — `MeshBuilder` */
import type { Discipline } from "../../../🧬️schema/🎬️timeline/🟦️.ts";
import { MeshBuilder, linear } from "../🧱️geometry/🟦️.ts";

type C4 = readonly [number, number, number, number];
type P3 = readonly [number, number, number];

/** 🧱️ A polygon `ps` with a colour per vertex, wound so that it faces `towards`. */
function face(b: MeshBuilder, ps: readonly P3[], cs: readonly C4[], towards: P3): void {
  const [a, p, q] = [ps[0]!, ps[1]!, ps[2]!];
  let nx = (p[1] - a[1]) * (q[2] - a[2]) - (p[2] - a[2]) * (q[1] - a[1]), ny = (p[2] - a[2]) * (q[0] - a[0]) - (p[0] - a[0]) * (q[2] - a[2]), nz = (p[0] - a[0]) * (q[1] - a[1]) - (p[1] - a[1]) * (q[0] - a[0]);
  const l = Math.hypot(nx, ny, nz) || 1;
  nx /= l; ny /= l; nz /= l;
  const flip = nx * (towards[0] - a[0]) + ny * (towards[1] - a[1]) + nz * (towards[2] - a[2]) < 0;
  const sign = flip ? -1 : 1, order = flip ? [...ps.keys()].reverse() : [...ps.keys()];
  const idx = order.map((k) => b.vertex(ps[k]![0], ps[k]![1], ps[k]![2], nx * sign, ny * sign, nz * sign, cs[k]!));
  for (let k = 1; k < idx.length - 1; k++) b.tri(idx[0]!, idx[k]!, idx[k + 1]!);
}

/** 🏟️ Half length and half width of the hall in metres and its height. */
export const HALL = { halfX: 21, halfZ: 13, heightM: 10 } as const;

/** 🏟️ The hall: `shell` (lit) and `panels` (unlit light panels of the ceiling). */
export function hallGeometry(): { readonly shell: MeshBuilder; readonly panels: MeshBuilder } {
  const shell = new MeshBuilder(), panels = new MeshBuilder();
  const { halfX: X, halfZ: Z, heightM: H } = HALL;
  const inside: P3 = [0, 4, 0];
  const floorA = linear("#b69462"), floorB = linear("#9c7b4d");
  face(shell, [[-X, -0.025, -Z], [-X, -0.025, Z], [X, -0.025, Z], [X, -0.025, -Z]], [floorB, floorB, floorB, floorB], inside);
  face(shell, [[-16.5, -0.024, -8.4], [-16.5, -0.024, 8.4], [16.5, -0.024, 8.4], [16.5, -0.024, -8.4]], [floorA, floorA, floorA, floorA], inside);
  const base = linear("#56606d"), mid = linear("#7a8593"), stripe = linear("#2c7a8c"), top = linear("#e6e9ee"), high = linear("#cdd2da");
  const wall = (p: readonly [number, number], q: readonly [number, number]): void => {
    const at = (t: readonly [number, number], y: number): P3 => [t[0], y, t[1]];
    face(shell, [at(p, 0), at(q, 0), at(q, 3.0), at(p, 3.0)], [base, base, mid, mid], inside);
    face(shell, [at(p, 3.0), at(q, 3.0), at(q, 3.35), at(p, 3.35)], [stripe, stripe, stripe, stripe], inside);
    face(shell, [at(p, 3.35), at(q, 3.35), at(q, H), at(p, H)], [top, top, high, high], inside);
  };
  wall([-X, -Z], [X, -Z]);
  wall([X, -Z], [X, Z]);
  wall([X, Z], [-X, Z]);
  wall([-X, Z], [-X, -Z]);
  const ceiling = linear("#bfc4cc");
  face(shell, [[-X, H, -Z], [X, H, -Z], [X, H, Z], [-X, H, Z]], [ceiling, ceiling, ceiling, ceiling], inside);
  const beam = linear("#9aa1ab");
  for (let x = -18; x <= 18; x += 6) face(shell, [[x - 0.15, H - 0.02, -Z], [x + 0.15, H - 0.02, -Z], [x + 0.15, H - 0.02, Z], [x - 0.15, H - 0.02, Z]], [beam, beam, beam, beam], inside);
  const lamp = linear("#fff4dc");
  for (let x = -15; x <= 15; x += 6) for (const z of [-6.5, 0, 6.5]) face(panels, [[x - 1.1, H - 0.04, z - 0.3], [x + 1.1, H - 0.04, z - 0.3], [x + 1.1, H - 0.04, z + 0.3], [x - 1.1, H - 0.04, z + 0.3]], [lamp, lamp, lamp, lamp], inside);
  const riser = linear("#2f3947"), seatA = linear("#3b6f86"), seatB = linear("#4b596c");
  for (const side of [-1, 1] as const) {
    for (let i = 0; i < 4; i++) {
      const zf = side * (Z - 3.6 + 0.9 * i), zb = side * (Z - 3.6 + 0.9 * (i + 1)), y0 = 0.45 * i, y1 = 0.45 * (i + 1);
      face(shell, [[-13, y0, zf], [13, y0, zf], [13, y1, zf], [-13, y1, zf]], [riser, riser, riser, riser], [0, 1, 0]);
      for (let s = 0; s < 13; s++) {
        const c = (s + i) % 2 === 0 ? seatA : seatB, x0 = -13 + 2 * s;
        face(shell, [[x0, y1, zf], [x0 + 2, y1, zf], [x0 + 2, y1, zb], [x0, y1, zb]], [c, c, c, c], [0, 6, 0]);
      }
    }
  }
  return { shell, panels };
}

/** 🏖️ Where the sea starts (towards `-z`) and the radius of the sky dome in metres. */
export const BEACH = { shoreZ: -48, seaEndZ: -118, skyRadiusM: 120, groundHalfX: 118, groundEndZ: 118 } as const;

/** 🏖️ The beach: `ground` (lit: sand, wet shore, foam, sea) and `sky` (unlit gradient dome, facing inwards). */
export function beachGeometry(): { readonly ground: MeshBuilder; readonly sky: MeshBuilder } {
  const ground = new MeshBuilder(), sky = new MeshBuilder();
  const { shoreZ, seaEndZ, skyRadiusM: R, groundHalfX: GX, groundEndZ: GZ } = BEACH;
  const up: P3 = [0, 5, 0];
  const near = linear("#e6d0a0"), far = linear("#d9c395"), wet = linear("#bfa676"), foam = linear("#f4fbff"), seaNear = linear("#49bcc8"), seaFar = linear("#2273a2");
  face(ground, [[-14, -0.03, -14], [-14, -0.03, 14], [14, -0.03, 14], [14, -0.03, -14]], [near, near, near, near], up);
  face(ground, [[-GX, -0.032, shoreZ + 4], [-GX, -0.032, GZ], [GX, -0.032, GZ], [GX, -0.032, shoreZ + 4]], [far, far, far, far], up);
  face(ground, [[-GX, -0.031, shoreZ], [-GX, -0.031, shoreZ + 4], [GX, -0.031, shoreZ + 4], [GX, -0.031, shoreZ]], [wet, far, far, wet], up);
  face(ground, [[-GX, -0.05, shoreZ - 1.4], [-GX, -0.05, shoreZ + 0.2], [GX, -0.05, shoreZ + 0.2], [GX, -0.05, shoreZ - 1.4]], [foam, foam, foam, foam], up);
  face(ground, [[-GX, -0.2, seaEndZ], [-GX, -0.2, shoreZ - 1.4], [GX, -0.2, shoreZ - 1.4], [GX, -0.2, seaEndZ]], [seaFar, seaNear, seaNear, seaFar], up);
  const rings = 7, segments = 28, horizon = linear("#dcecf5"), mid = linear("#9fcbec"), zenith = linear("#3f86d0"), below = linear("#c9dde8");
  const colourAt = (elev: number): C4 => {
    const k = Math.max(0, elev) / (Math.PI / 2), mix = (a: C4, c: C4, t: number): C4 => [a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t, a[2] + (c[2] - a[2]) * t, 1];
    return elev < 0 ? below : k < 0.35 ? mix(horizon, mid, k / 0.35) : mix(mid, zenith, (k - 0.35) / 0.65);
  };
  const ringAt = (r: number): number[] => {
    const elev = -0.12 + (r / rings) * (Math.PI / 2 + 0.12), y = R * Math.sin(elev), rr = R * Math.cos(elev), out: number[] = [];
    for (let s = 0; s < segments; s++) {
      const a = (2 * Math.PI * s) / segments;
      out.push(sky.vertex(rr * Math.cos(a), y, rr * Math.sin(a), -Math.cos(a), -Math.sin(elev), -Math.sin(a), colourAt(elev)));
    }
    return out;
  };
  let prev = ringAt(0);
  for (let r = 1; r <= rings; r++) {
    const next = ringAt(r);
    for (let s = 0; s < segments; s++) {
      const n = (s + 1) % segments;
      sky.tri(prev[s]!, prev[n]!, next[s]!);
      sky.tri(prev[n]!, next[n]!, next[s]!);
    }
    prev = next;
  }
  const cap = sky.vertex(0, R, 0, 0, -1, 0, zenith);
  for (let s = 0; s < segments; s++) sky.tri(prev[s]!, prev[(s + 1) % segments]!, cap);
  return { ground, sky };
}

/** 💡️ Light, hemisphere ambient and backdrop of a discipline: the hall has soft light from the ceiling, the beach a low, warm, crisp sun. Colours are linear (light) and straight sRGB (background). */
export interface Lighting {
  readonly direction: readonly [number, number, number];
  readonly colour: readonly [number, number, number];
  readonly sky: readonly [number, number, number];
  readonly ground: readonly [number, number, number];
  readonly background: readonly [number, number, number, number];
  readonly shadowAlpha: number;
  readonly shadowCrisp: boolean;
}

const unit = (v: readonly [number, number, number]): [number, number, number] => {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
};

/** 💡️ The light of each discipline. */
export const LIGHTING: Readonly<Record<Discipline, Lighting>> = {
  indoor: { direction: unit([0.18, 0.95, 0.25]), colour: [0.52, 0.5, 0.46], sky: [0.56, 0.58, 0.62], ground: [0.38, 0.35, 0.31], background: [0.1, 0.11, 0.13, 1], shadowAlpha: 0.34, shadowCrisp: false },
  beach: { direction: unit([0.5, 0.72, 0.42]), colour: [0.88, 0.82, 0.7], sky: [0.4, 0.48, 0.6], ground: [0.46, 0.4, 0.3], background: [0.78, 0.88, 0.95, 1], shadowAlpha: 0.5, shadowCrisp: true },
};

/** ⬛️ The flat light and backdrop of high contrast: no environment, the court on black. */
export const HIGH_CONTRAST: Lighting = { direction: unit([0.3, 0.9, 0.3]), colour: [0.6, 0.6, 0.6], sky: [0.6, 0.6, 0.6], ground: [0.45, 0.45, 0.45], background: [0, 0, 0, 1], shadowAlpha: 0.5, shadowCrisp: false };
