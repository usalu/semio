/** 📐 Exact transformed extrema of authored path segments. */
import type { PathSegment, Vec2 } from "../../📐️drawing-contract/🟦️.ts";

type Affine = readonly [number, number, number, number, number, number, ...number[]];
const TAU = Math.PI * 2;
const mod = (x: number) => ((x % TAU) + TAU) % TAU;

/** 📏 Emits the endpoints and interior extrema required for the transformed path bounds. */
export function includePathExtremaV1(segments: readonly PathSegment[], m: Affine, include: (x: number, y: number) => void): void {
  const point = (p: Vec2): Vec2 => [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
  const emit = (p: Vec2) => include(p[0], p[1]);
  let current: Vec2 = [0, 0], start: Vec2 = current;
  for (const segment of segments) {
    if (segment.kind === "close") { emit(point(start)); current = start; continue; }
    const end = segment.to;
    if (segment.kind === "move") { current = start = end; emit(point(end)); continue; }
    const p0 = point(current), p3 = point(end);
    emit(p0); emit(p3);
    if (segment.kind === "quad" || segment.kind === "cubic") {
      const p1 = point(segment.kind === "quad" ? segment.ctrl : segment.ctrl1);
      const p2 = segment.kind === "cubic" ? point(segment.ctrl2) : null;
      for (let axis = 0; axis < 2; axis++) {
        const a = p0[axis]!, b = p1[axis]!, c = p2?.[axis] ?? p3[axis]!, d = p3[axis]!;
        let roots: number[];
        if (!p2) roots = a - 2 * b + c === 0 ? [] : [(a - b) / (a - 2 * b + c)];
        else {
          const q = -a + 3 * b - 3 * c + d, r = 2 * (a - 2 * b + c), s = b - a;
          const discriminant = r * r - 4 * q * s;
          roots = Math.abs(q) < 1e-14 ? (r === 0 ? [] : [-s / r]) : discriminant < 0 ? [] : [(-r + Math.sqrt(discriminant)) / (2 * q), (-r - Math.sqrt(discriminant)) / (2 * q)];
        }
        for (const t of roots) if (t > 0 && t < 1) {
          const u = 1 - t;
          emit(p2 ? [u**3*p0[0]+3*u*u*t*p1[0]+3*u*t*t*p2[0]+t**3*p3[0], u**3*p0[1]+3*u*u*t*p1[1]+3*u*t*t*p2[1]+t**3*p3[1]] : [u*u*p0[0]+2*u*t*p1[0]+t*t*p3[0], u*u*p0[1]+2*u*t*p1[1]+t*t*p3[1]]);
        }
      }
    } else if (segment.kind === "arc" && segment.rx && segment.ry && (current[0] !== end[0] || current[1] !== end[1])) {
      let rx = Math.abs(segment.rx), ry = Math.abs(segment.ry);
      const phi = segment.rotation * Math.PI / 180, co = Math.cos(phi), si = Math.sin(phi), dx = (current[0]-end[0])/2, dy = (current[1]-end[1])/2, x = co*dx+si*dy, y = -si*dx+co*dy;
      let norm = Math.hypot(x/rx,y/ry); if (!Number.isFinite(norm)) { const correctedRx = Math.hypot(x,y*(rx/ry)), correctedRy = Math.hypot(x*(ry/rx),y); rx = correctedRx; ry = correctedRy; norm = Math.hypot(x/rx,y/ry); } else if (norm > 1) { rx *= norm; ry *= norm; norm = Math.hypot(x/rx,y/ry); }
      const root = (segment.largeArc === segment.sweep ? -1 : 1)*Math.sqrt(Math.max(0,1-norm*norm)), cx = rx*(y/ry/norm)*root, cy = -ry*(x/rx/norm)*root;
      const center = point([co*cx-si*cy+(current[0]+end[0])/2,si*cx+co*cy+(current[1]+end[1])/2]);
      const ux = (x-cx)/rx, uy = (y-cy)/ry, vx = (-x-cx)/rx, vy = (-y-cy)/ry, begin = Math.atan2(uy,ux);
      let delta = Math.atan2(ux*vy-uy*vx,ux*vx+uy*vy); if (!segment.sweep && delta>0) delta-=TAU; else if (segment.sweep && delta<0) delta+=TAU;
      const u: Vec2 = [m[0]*rx*co+m[2]*rx*si,m[1]*rx*co+m[3]*rx*si], v: Vec2 = [-m[0]*ry*si+m[2]*ry*co,-m[1]*ry*si+m[3]*ry*co];
      for (let axis=0;axis<2;axis++) for (const angle of [Math.atan2(v[axis]!,u[axis]!),Math.atan2(v[axis]!,u[axis]!)+Math.PI]) {
        if ((delta >= 0 ? mod(angle-begin) : mod(begin-angle)) <= Math.abs(delta)+1e-12) emit([center[0]+u[0]*Math.cos(angle)+v[0]*Math.sin(angle),center[1]+u[1]*Math.cos(angle)+v[1]*Math.sin(angle)]);
      }
    }
    current = end;
  }
}
