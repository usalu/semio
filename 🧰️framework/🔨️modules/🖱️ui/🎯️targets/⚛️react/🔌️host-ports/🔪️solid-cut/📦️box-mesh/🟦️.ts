/** 📦️ Certifies the render mesh coverage of a proven local box. */
import type { CutPoint } from "../🟦️.ts";

type Triangle = readonly [CutPoint, CutPoint, CutPoint];
type Edge = readonly [CutPoint, CutPoint];

const MAX_TRIANGLES = 100_000;

class FaceCoverage {
  private readonly internal = new Map<string, number>();
  private unpaired = 0;
  private readonly perimeter = Array.from({ length: 4 }, () => new Map<number, number>());

  private readonly u: number;
  private readonly v: number;
  private readonly width: number;
  private readonly height: number;

  constructor(u: number, v: number, width: number, height: number) {
    this.u = u;
    this.v = v;
    this.width = width;
    this.height = height;
  }

  add([a, b]: Edge): boolean {
    const { u, v, width, height } = this;
    if (a[u] === b[u] && (a[u] === 0 || a[u] === width)) return this.addBoundary(a[u] === 0 ? 0 : 1, a[v]!, b[v]!);
    if (a[v] === b[v] && (a[v] === 0 || a[v] === height)) return this.addBoundary(a[v] === 0 ? 2 : 3, a[u]!, b[u]!);
    const first = `${a[u]},${a[v]}`, last = `${b[u]},${b[v]}`;
    const forward = first < last;
    const key = forward ? `${first}/${last}` : `${last}/${first}`;
    const direction = forward ? 1 : -1;
    const seen = this.internal.get(key);
    if (seen === undefined) {
      this.internal.set(key, direction);
      this.unpaired++;
    } else {
      if (seen !== -direction) return false;
      this.internal.set(key, 0);
      this.unpaired--;
    }
    return true;
  }

  private addBoundary(side: number, a: number, b: number): boolean {
    const spans = this.perimeter[side]!, start = Math.min(a, b);
    if (a === b || spans.has(start)) return false;
    spans.set(start, Math.max(a, b));
    return true;
  }

  *complete(): Generator<void, boolean> {
    if (this.unpaired) return false;
    for (const [side, spans] of this.perimeter.entries()) {
      let position = 0;
      for (let remaining = spans.size; remaining > 0; remaining--) {
        yield;
        const next = spans.get(position);
        if (next === undefined) return false;
        position = next;
      }
      if (position !== (side < 2 ? this.height : this.width)) return false;
    }
    return true;
  }
}

/** 🪡️ Opposite interior edges cancel and outward triangles with a single complete perimeter cover each face exactly once. */
export function* coversBox(size: CutPoint, triangles: readonly Triangle[]): Generator<void, boolean> {
  if (triangles.length < 12 || triangles.length > MAX_TRIANGLES || !size.every(extent => Number.isSafeInteger(extent) && extent > 0)) return false;
  const faces = Array.from({ length: 6 }, (_, index) => {
    const axis = Math.floor(index / 2), u = (axis + 1) % 3, v = (axis + 2) % 3;
    return new FaceCoverage(u, v, size[u]!, size[v]!);
  });
  for (const [a, b, c] of triangles) {
    yield;
    if (![a, b, c].every(point => point.every((value, axis) => value >= 0 && value <= size[axis]!))) return false;
    const axis = size.findIndex((extent, at) => (a[at] === 0 || a[at] === extent) && a[at] === b[at] && a[at] === c[at]);
    if (axis === -1) return false;
    const u = (axis + 1) % 3, v = (axis + 2) % 3, upper = a[axis] !== 0;
    const cross = (b[u]! - a[u]!) * (c[v]! - a[v]!) - (b[v]! - a[v]!) * (c[u]! - a[u]!);
    const roundoff = 32 * Number.EPSILON * size[u]! * size[v]!;
    if ((upper ? cross : -cross) <= roundoff) return false;
    const face = faces[2 * axis + Number(upper)]!;
    if (!face.add([a, b]) || !face.add([b, c]) || !face.add([c, a])) return false;
  }
  for (const face of faces) if (!(yield* face.complete())) return false;
  return true;
}
