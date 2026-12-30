/** 🎯️ How far the tessellation of a solid stays from its true surface, and the fewest segments of a circle that keep it within a tolerance: a drawing at a scale asks for no more triangles than its paper shows.
 * The bound follows the curvature of every solid: an ellipsoid is judged facet by facet (a thin or small one needs few segments, whatever its longest radius), a capsule and a rounded box as doubly curved, a revolved profile and a loft ring by ring. Segment counts a solid authors itself are kept.
 * @see ../📏️segments/🟦️.ts — how the kernel turns a quality into segments
 * @see ../🌀️revolved/🟦️.ts */
import type { EllipsoidSolid, LoftSolid, Quality, Solid } from "../../🧬️schema/🟦️.ts";
import { TAU } from "../../🧮️math/🟦️.ts";
import * as portable from "../../🧮️math/🎯️portable/🟦️.ts";

const FEWEST = 4;
const MOST = 256;
const LOFT_SAMPLES = 8;

/** 🥚️ Every cell of the latitude and longitude grid is flat, so its distance to the parallel tangent plane of the ellipsoid is exact; by symmetry one octant is judged. */
function ellipsoidDeviation([rx, ry, rz]: readonly number[], segments: number): number {
  const latitudes = Math.max(2, Math.ceil(segments / 2));
  const k = portable.cos(Math.PI / segments), rise = k * portable.cos(Math.PI / (2 * latitudes));
  let worst = 0;
  for (let i = 0; i < Math.ceil(latitudes / 2); i++) {
    const beta = -Math.PI / 2 + (Math.PI * (i + 0.5)) / latitudes;
    const c = portable.cos(beta), s = k * portable.sin(beta);
    const length = Math.sqrt(c * c + s * s);
    for (let j = 0; j < Math.ceil(segments / 4); j++) {
      const theta = (TAU * (j + 0.5)) / segments;
      const x = (c * portable.sin(theta)) / rx!, y = s / ry!, z = (c * portable.cos(theta)) / rz!;
      worst = Math.max(worst, (length - rise) / Math.sqrt(x * x + y * y + z * z));
    }
  }
  return worst;
}

function loftDeviation(sections: LoftSolid["sections"], segments: number): number {
  let worst = 0;
  for (const { rx, ry, exponent = 2 } of sections) {
    const e = 2 / exponent;
    const at = (theta: number): [number, number] => {
      const c = portable.cos(theta), s = portable.sin(theta);
      return [rx * Math.sign(c) * portable.pow(Math.abs(c), e), ry * Math.sign(s) * portable.pow(Math.abs(s), e)];
    };
    for (let j = 0; j < segments; j++) {
      const [ax, ay] = at((TAU * j) / segments), [bx, by] = at((TAU * (j + 1)) / segments);
      const dx = bx - ax, dy = by - ay, square = dx * dx + dy * dy;
      for (let k = 1; k < LOFT_SAMPLES; k++) {
        const [px, py] = at((TAU * (j + k / LOFT_SAMPLES)) / segments);
        const t = square > 0 ? Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / square)) : 0;
        worst = Math.max(worst, portable.hypot(px - ax - t * dx, py - ay - t * dy));
      }
    }
  }
  return worst;
}

/** 📏️ An upper bound in metres of the distance between the surface of one copy of a solid, after its `transform`, and the mesh the kernel makes of it with `segments` segments per circle; 0 where the segments change nothing. */
export function deviationOf(solid: Solid, segments: number): number {
  const scale = (solid.transform?.scale ?? [1, 1, 1]).map(Math.abs);
  const largest = Math.max(...scale);
  const half = Math.PI / segments;
  switch (solid.kind) {
    case "ellipsoid":
      return ellipsoidDeviation((solid as EllipsoidSolid).radii.map((r, i) => r * scale[i]!), segments);
    case "capsule":
      return largest * Math.max(solid.r0, solid.r1) * Math.max(1, solid.lateralScale ?? 1) * (1 - portable.cos(half) * portable.cos(Math.PI / (4 * Math.max(2, Math.ceil(segments / 4)))));
    case "box": {
      const radius = Math.max(0, Math.min(solid.cornerRadius ?? 0, ...solid.size.map((size) => size / 2)));
      return largest * radius * (1 - portable.cos(Math.PI / (8 * Math.max(2, Math.ceil(segments / 4)))) ** 2);
    }
    case "revolve":
      return solid.segments !== undefined ? 0 : largest * Math.max(0, ...solid.profile.map((p) => p[1])) * Math.max(1, solid.lateralScale ?? 1) * (1 - portable.cos(half));
    case "loft":
      return solid.segments !== undefined ? 0 : largest * loftDeviation(solid.sections, segments);
    default:
      return 0;
  }
}

/** 🎚️ The quality that tessellates a solid with the fewest segments (even, 4 to 256) whose {@link deviationOf} stays within `chordM`. */
export function qualityWithin(solid: Solid, chordM: number): Quality {
  let segments = FEWEST;
  while (segments < MOST && deviationOf(solid, segments) > chordM) segments += 2;
  return { chordM, minSegments: segments, maxSegments: segments };
}
