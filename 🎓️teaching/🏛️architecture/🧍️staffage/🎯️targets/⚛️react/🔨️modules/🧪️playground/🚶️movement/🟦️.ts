/** 🚶️ Distance-based travel along a placement's waypoints over its timeline window. */
export type Point = { readonly xM: number; readonly zM: number };
export type Route = Point & { readonly path?: readonly Point[]; readonly startS: number; readonly durationS: number | null; readonly autoTiming?: boolean; readonly speedMS?: number; readonly speed?: number };
type Vertex = { readonly point: Point; readonly distance: number };

const cache = new WeakMap<Route, readonly Vertex[]>();
const tangent = (left: number, right: number): number => left * right <= 0 ? 0 : 2 * left * right / (left + right);
const coordinate = (a: number, b: number, c: number, d: number, t: number): number => {
  const v0 = tangent(b - a, c - b);
  const v1 = tangent(c - b, d - c);
  const value = (2 * b - 2 * c + v0 + v1) * t ** 3 + (-3 * b + 3 * c - 2 * v0 - v1) * t ** 2 + v0 * t + b;
  return Math.max(Math.min(b, c), Math.min(Math.max(b, c), value));
};
const extrapolate = (a: Point, b: Point): Point => ({ xM: 2 * a.xM - b.xM, zM: 2 * a.zM - b.zM });

/** 📍️ Smooth route samples and their cumulative distances in metres. */
export function routeVertices(route: Route): readonly Vertex[] {
  const cached = cache.get(route);
  if (cached) return cached;
  const points = [route, ...(route.path ?? [])].filter((point, index, all) => index === 0 || point.xM !== all[index - 1]!.xM || point.zM !== all[index - 1]!.zM);
  const vertices: Vertex[] = [{ point: { xM: route.xM, zM: route.zM }, distance: 0 }];
  for (let i = 0; i < points.length - 1; i++) {
    const b = points[i]!, c = points[i + 1]!;
    const a = points[i - 1] ?? extrapolate(b, c);
    const d = points[i + 2] ?? extrapolate(c, b);
    for (let step = 1; step <= 64; step++) {
      const t = step / 64;
      const point = { xM: coordinate(a.xM, b.xM, c.xM, d.xM, t), zM: coordinate(a.zM, b.zM, c.zM, d.zM, t) };
      const previous = vertices[vertices.length - 1]!;
      vertices.push({ point, distance: previous.distance + Math.hypot(point.xM - previous.point.xM, point.zM - previous.point.zM) });
    }
  }
  cache.set(route, vertices);
  return vertices;
}

/** 📏️ Length of the same sampled curve used for travel and rendering. */
export function routeLength(route: Route): number {
  const vertices = routeVertices(route);
  return vertices[vertices.length - 1]!.distance;
}

/** ⏳️ Duration derived from travel speed when automatic timing is enabled. */
export function effectiveRouteDuration(route: Route, timelineS: number): number {
  const speed = route.speedMS ?? 1.4;
  const rate = route.speed ?? 1;
  if (route.autoTiming && Number.isFinite(speed) && speed > 0 && Number.isFinite(rate) && rate > 0) return routeLength(route) / (speed * rate);
  return route.durationS === null ? Math.max(0, timelineS - route.startS) : Math.max(0, route.durationS);
}

const segmentAtDistance = (route: Route, distance: number): { previous: Vertex; next: Vertex; part: number } | null => {
  const vertices = routeVertices(route);
  const total = vertices[vertices.length - 1]!.distance;
  if (total === 0) return null;
  const wanted = Math.min(total, Math.max(0, distance));
  let low = 1, high = vertices.length - 1;
  while (low < high) {
    const mid = Math.floor((low + high) / 2);
    if (vertices[mid]!.distance < wanted) low = mid + 1;
    else high = mid;
  }
  const previous = vertices[low - 1]!, next = vertices[low]!;
  return { previous, next, part: (wanted - previous.distance) / (next.distance - previous.distance) };
};

/** 📍️ Position at a distance along the route, clamped to its endpoints. */
export function positionAtDistance(route: Route, distance: number): Point {
  const segment = segmentAtDistance(route, distance);
  if (!segment) return { xM: route.xM, zM: route.zM };
  const { previous, next, part } = segment;
  return { xM: previous.point.xM + (next.point.xM - previous.point.xM) * part, zM: previous.point.zM + (next.point.zM - previous.point.zM) * part };
}

/** 🧭️ Direction at a distance along the route. */
export function headingAtDistance(route: Route, distance: number): number {
  const segment = segmentAtDistance(route, distance);
  return segment ? Math.atan2(segment.next.point.zM - segment.previous.point.zM, segment.next.point.xM - segment.previous.point.xM) * 180 / Math.PI : 0;
}

const distanceAtTime = (route: Route, timeS: number, timelineS: number): number => {
  const duration = effectiveRouteDuration(route, timelineS);
  return routeLength(route) * (duration <= 0 ? 0 : Math.min(1, Math.max(0, (timeS - route.startS) / duration)));
};

/** ⏱️ The actor's position at an instant, held outside its window. */
export function positionAt(route: Route, timeS: number, timelineS: number): Point {
  return positionAtDistance(route, distanceAtTime(route, timeS, timelineS));
}

/** 🧭️ Direction of travel in degrees, measured from ahead towards the left. */
export function headingAt(route: Route, timeS: number, timelineS: number): number {
  return headingAtDistance(route, distanceAtTime(route, timeS, timelineS));
}
