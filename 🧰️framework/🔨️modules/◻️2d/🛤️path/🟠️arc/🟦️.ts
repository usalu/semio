import type { PathSegment, Vec2 } from "../../📐️drawing-contract/🟦️.ts";

/** 🟠 Resolves an SVG endpoint arc into its centre, axes and signed parameter sweep. */
export function endpointArcV1(from: Vec2, { to, rx, ry, rotation, largeArc, sweep }: Extract<PathSegment, { kind: "arc" }>) {
  rx = Math.abs(rx);
  ry = Math.abs(ry);
  if (!rx || !ry || (from[0] === to[0] && from[1] === to[1])) return null;
  const phi = (rotation % 360) * Math.PI / 180;
  const c = Math.cos(phi), s = Math.sin(phi);
  const dx = (from[0] - to[0]) / 2, dy = (from[1] - to[1]) / 2;
  const x = c * dx + s * dy, y = -s * dx + c * dy;
  let norm = Math.hypot(x / rx, y / ry);
  if (!Number.isFinite(norm)) {
    const correctedRx = Math.hypot(x, y * (rx / ry)), correctedRy = Math.hypot(x * (ry / rx), y);
    rx = correctedRx;
    ry = correctedRy;
    norm = Math.hypot(x / rx, y / ry);
  } else if (norm > 1) {
    rx *= norm;
    ry *= norm;
    norm = Math.hypot(x / rx, y / ry);
  }
  if (!Number.isFinite(rx) || !Number.isFinite(ry) || !Number.isFinite(norm) || norm === 0) return null;
  const sign = largeArc === sweep ? -1 : 1, root = sign * Math.sqrt(Math.max(0, 1 - norm * norm));
  const cx = rx * (y / ry / norm) * root, cy = -ry * (x / rx / norm) * root;
  const center: Vec2 = [c * cx - s * cy + (from[0] + to[0]) / 2, s * cx + c * cy + (from[1] + to[1]) / 2];
  const ux = (x - cx) / rx, uy = (y - cy) / ry, vx = (-x - cx) / rx, vy = (-y - cy) / ry;
  let delta = Math.atan2(ux * vy - uy * vx, ux * vx + uy * vy);
  if (!sweep && delta > 0) delta -= 2 * Math.PI;
  else if (sweep && delta < 0) delta += 2 * Math.PI;
  return { center, u: [rx * c, rx * s] as Vec2, v: [-ry * s, ry * c] as Vec2, start: Math.atan2(uy, ux), sweep: delta };
}

/** 📐️ Emits the in-sweep points that bound an endpoint arc under the given affine axes. */
export function includeArcExtremaV1(from: Vec2, segment: Extract<PathSegment, { kind: "arc" }>, transform: readonly number[] | undefined, include: (x: number, y: number) => void): void {
  const arc = endpointArcV1(from, segment);
  if (!arc) return;
  const [a = 1, b = 0, c = 0, d = 1] = transform ?? [];
  const { center, u, v, start, sweep } = arc;
  const horizontal = Math.atan2(a * v[0] + c * v[1], a * u[0] + c * u[1]);
  const vertical = Math.atan2(b * v[0] + d * v[1], b * u[0] + d * u[1]);
  const turn = 2 * Math.PI;
  for (const angle of [horizontal, horizontal + Math.PI, vertical, vertical + Math.PI]) {
    const relative = sweep >= 0 ? angle - start : start - angle;
    if (((relative % turn) + turn) % turn > Math.abs(sweep) + 1e-12) continue;
    const cos = Math.cos(angle), sin = Math.sin(angle);
    include(center[0] + u[0] * cos + v[0] * sin, center[1] + u[1] * cos + v[1] * sin);
  }
}
