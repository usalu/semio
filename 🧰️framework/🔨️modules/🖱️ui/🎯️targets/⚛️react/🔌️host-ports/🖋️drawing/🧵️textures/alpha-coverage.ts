/** 🧭 Coordinates of a texture sample. */
export type Uv = readonly [number, number];
/** ⚖️ Coordinates relative to the original triangle. */
export type Barycentric = readonly [number, number, number];
/** 🔁 Texture coordinate wrapping. */
export type AlphaWrap = "clamp" | "repeat" | "mirror";
/** 🧩 A convex region with constant sampled opacity. */
export type AlphaFragment = { vertices: Barycentric[]; opacity: number };

const triangle: Barycentric[] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const limit = 4096;

function clip(vertices: readonly Barycentric[], value: (vertex: Barycentric) => number): Barycentric[] {
  const result: Barycentric[] = [];
  for (let i = 0; i < vertices.length; i++) {
    const a = vertices[i]!, b = vertices[(i + 1) % vertices.length]!;
    const da = value(a), db = value(b), insideA = da >= 0, insideB = db >= 0;
    if (insideA) result.push(a);
    if (insideA !== insideB) {
      const t = da / (da - db);
      result.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])]);
    }
  }
  const unique = result.filter((point, i) => i === 0 || point.some((value, axis) => Math.abs(value - result[i - 1]![axis]!) > 1e-14));
  if (unique.length > 1 && unique[0]!.every((value, axis) => Math.abs(value - unique[unique.length - 1]![axis]!) <= 1e-14)) unique.pop();
  return unique;
}

function hasArea(vertices: readonly Barycentric[]): boolean {
  const doubled = vertices.reduce((sum, a, i) => {
    const b = vertices[(i + 1) % vertices.length]!;
    return sum + a[1] * b[2] - a[2] * b[1];
  }, 0);
  return Math.abs(doubled) > 1e-14;
}

/** 🪒️ Retains the portion of a convex patch between two affine alpha contours. */
export function clipAlphaRange(vertices: readonly Barycentric[], alpha: (point: Barycentric) => number,
  minimum: number, maximum = Infinity): Barycentric[] {
  const lower = clip(vertices, point => alpha(point) - minimum);
  const bounded = maximum < Infinity && lower.length >= 3 ? clip(lower, point => maximum - alpha(point)) : lower;
  return hasArea(bounded) ? bounded : [];
}

/** ✂️ Split a barycentric polygon into sampled texel regions, yielding between examined tiles. */
export function* clipAlphaTriangle(uv: readonly [Uv, Uv, Uv], width: number, height: number, sample: (u: number, v: number) => number, wrapS: AlphaWrap, wrapT: AlphaWrap, polygon: readonly Barycentric[] = triangle, canMerge: (opacity: number) => boolean = () => true): Generator<AlphaFragment | undefined> {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1 || uv.some((point) => point.some((value) => !Number.isFinite(value)))) throw new RangeError("Invalid alpha texture coordinates or dimensions");
  if (polygon.length < 3) return;
  const coordinate = (vertex: Barycentric, axis: number) => vertex[0] * uv[0][axis]! + vertex[1] * uv[1][axis]! + vertex[2] * uv[2][axis]!;
  const range = (axis: number, size: number, wrap: AlphaWrap) => {
    const values = polygon.map((vertex) => coordinate(vertex, axis) * size);
    let min = Math.floor(Math.min(...values)), max = Math.floor(Math.max(...values));
    if (wrap === "clamp") { min = Math.max(0, Math.min(size - 1, min)); max = Math.max(0, Math.min(size - 1, max)); }
    if (!Number.isSafeInteger(min) || !Number.isSafeInteger(max)) throw new RangeError("Alpha texture coordinates exceed supported range");
    return [min, max] as const;
  };
  const [minX, maxX] = range(0, width, wrapS), [minY, maxY] = range(1, height, wrapT);
  if ((maxX - minX + 1) * (maxY - minY + 1) > limit) throw new RangeError("Alpha texture coverage exceeds tile limit");
  type Rectangle = { left: number; right: number; top: number; bottom: number; opacity: number };
  const fragment = ({ left, right, top, bottom, opacity }: Rectangle): AlphaFragment | undefined => {
    let vertices = [...polygon];
    const bounds: [number, number, number, boolean][] = [
      [0, left / width, 1, wrapS === "clamp" && left === 0],
      [0, (right + 1) / width, -1, wrapS === "clamp" && right === width - 1],
      [1, top / height, 1, wrapT === "clamp" && top === 0],
      [1, (bottom + 1) / height, -1, wrapT === "clamp" && bottom === height - 1],
    ];
    for (const [axis, bound, sign, unbounded] of bounds) {
      if (unbounded) continue;
      vertices = clip(vertices, (vertex) => sign * (coordinate(vertex, axis) - bound));
      if (vertices.length < 3) break;
    }
    return hasArea(vertices) ? { vertices, opacity } : undefined;
  };
  let active: Rectangle[] = [];
  for (let y = minY; y <= maxY; y++) {
    const runs: Rectangle[] = [];
    let run: Rectangle | undefined;
    for (let x = minX; x <= maxX; x++) {
      const opacity = sample((x + 0.5) / width, (y + 0.5) / height);
      if (run && (opacity !== run.opacity || !canMerge(opacity))) { runs.push(run); run = undefined; }
      if (opacity > 0) {
        if (run) run.right = x;
        else run = { left: x, right: x, top: y, bottom: y, opacity };
      }
      yield undefined;
    }
    if (run) runs.push(run);
    const next: Rectangle[] = [];
    for (const current of runs) {
      const index = active.findIndex((previous) => previous.left === current.left && previous.right === current.right && previous.opacity === current.opacity && canMerge(current.opacity));
      if (index >= 0) {
        const previous = active.splice(index, 1)[0]!;
        previous.bottom = y;
        next.push(previous);
      } else next.push(current);
    }
    for (const previous of active) yield fragment(previous);
    active = next;
  }
  for (const previous of active) yield fragment(previous);
}

/** 🌫️ Clips a convex patch against a continuously filtered alpha contour. */
export function* clipFilteredAlpha(vertices: readonly Barycentric[], alpha: (point: Barycentric) => number, cutoff: number, maxDepth: number): Generator<Barycentric[] | undefined> {
  if (vertices.length < 3 || !hasArea(vertices)) return;
  const mix = (a: Barycentric, b: Barycentric, t = 0.5): Barycentric => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
  const values = vertices.map(alpha);
  const center: Barycentric = [0, 1, 2].map((axis) => vertices.reduce((sum, p) => sum + p[axis]!, 0) / vertices.length) as unknown as Barycentric;
  const deviation = Math.max(Math.abs(alpha(center) - values.reduce((a, b) => a + b, 0) / values.length), ...vertices.flatMap((p, i) => vertices.slice(i + 1).map((q, offset) => Math.abs(alpha(mix(p, q)) - (values[i]! + values[i + offset + 1]!) / 2))));
  if (deviation <= 1e-12) {
    const polygon = clipAlphaRange(vertices, alpha, cutoff);
    if (polygon.length) yield polygon;
    return;
  }
  const crossing = (a: Barycentric, b: Barycentric, insideA: boolean): Barycentric => {
    let left = a, right = b;
    for (let i = 0; i < 40; i++) {
      const middle = mix(left, right);
      if ((alpha(middle) >= cutoff) === insideA) left = middle;
      else right = middle;
    }
    return mix(left, right);
  };
  function* visit(points: [Barycentric, Barycentric, Barycentric], depth: number): Generator<Barycentric[] | undefined> {
    yield undefined;
    const [a, b, c] = points, ab = mix(a, b), bc = mix(b, c), ca = mix(c, a);
    const middle: Barycentric = [(a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3, (a[2] + b[2] + c[2]) / 3];
    const [va, vb, vc] = points.map(alpha) as [number, number, number];
    const samples = [alpha(ab), alpha(bc), alpha(ca), alpha(middle)];
    const error = Math.max(Math.abs(samples[0]! - (va + vb) / 2), Math.abs(samples[1]! - (vb + vc) / 2), Math.abs(samples[2]! - (vc + va) / 2), Math.abs(samples[3]! - (va + vb + vc) / 3));
    const low = Math.min(va, vb, vc, ...samples), high = Math.max(va, vb, vc, ...samples);
    if (high + 4 * error < cutoff) return;
    if (low - 4 * error >= cutoff) { yield points; return; }
    if (depth < maxDepth && error > 1 / 4096) {
      yield* visit([a, ab, ca], depth + 1);
      yield* visit([ab, b, bc], depth + 1);
      yield* visit([ca, bc, c], depth + 1);
      yield* visit([ab, bc, ca], depth + 1);
      return;
    }
    const result: Barycentric[] = [];
    const vertexValues = [va, vb, vc];
    for (let i = 0; i < 3; i++) {
      const j = (i + 1) % 3, insideA = vertexValues[i]! >= cutoff, insideB = vertexValues[j]! >= cutoff;
      if (insideA) result.push(points[i]!);
      if (insideA !== insideB) result.push(crossing(points[i]!, points[j]!, insideA));
    }
    if (hasArea(result)) yield result;
  }
  for (let i = 1; i + 1 < vertices.length; i++) yield* visit([vertices[0]!, vertices[i]!, vertices[i + 1]!], 0);
}
