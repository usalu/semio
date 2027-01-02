/** 🫧️ Refines corroborating section loops on the closed shells of a spherical difference. */
import { Line3, Vector3, type Matrix4 } from "three";
import { triangulateSectionLoops, type SectionBody, type SectionPoint, type SectionSegment } from "../../../✂️section-cut/🟦️.ts";
import type { SphereCutSphere } from "../../../🔪️solid-cut/🌐️sphere-cut/🟦️.ts";
import { exactSpherePlaneDisk, planeMissesSphereInterior } from "../../../🔪️solid-cut/🌐️sphere-source/contact.ts";
import { matchingLoop, sampleDiskCap, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";
import { diskDifference, diskDifferenceMultiple, diskDifferenceEnclosedUnion, diskDifferencePairUnion, type SectionDisk } from "./disk-difference.ts";

export interface SphereCavitySection {
  readonly shells: readonly SphereCutSphere[];
  readonly maxAngle: number;
  readonly crossings?: readonly SphereCutSphere[];
  readonly union?: readonly [SphereCutSphere, SphereCutSphere];
  readonly crossingUnion?: readonly [SphereCutSphere, SphereCutSphere];
}

const generatedSections = new WeakSet<SphereCavitySection>();

/** 🔏️ Records the analytic solid supplied by the closed spherical cut generator. */
export function registerGeneratedSphereSection(section: SphereCavitySection): SphereCavitySection {
  const copy = (sphere: SphereCutSphere): SphereCutSphere => Object.freeze({ center: Object.freeze([...sphere.center]) as unknown as SphereCutSphere["center"], radius: sphere.radius });
  const pair = (spheres: readonly [SphereCutSphere, SphereCutSphere]) => Object.freeze([copy(spheres[0]), copy(spheres[1])] as const);
  const result: SphereCavitySection = Object.freeze({
    shells: Object.freeze(section.shells.map(copy)), maxAngle: section.maxAngle,
    ...(section.crossings === undefined ? {} : { crossings: Object.freeze(section.crossings.map(copy)) }),
    ...(section.union === undefined ? {} : { union: pair(section.union) }),
    ...(section.crossingUnion === undefined ? {} : { crossingUnion: pair(section.crossingUnion) }),
  });
  generatedSections.add(result);
  return result;
}

const disk = { min: -1, max: 1, midpoint: [0, 0] } as const;

function sliceDisk(shell: SphereCutSphere, origin: Vector3, normal: Vector3, angle: number, tolerance: number): (SectionDisk & { minimum: number }) | null | undefined {
  const center = new Vector3(...shell.center), height = origin.clone().sub(center).dot(normal);
  const absolute = Math.abs(height);
  if (absolute > shell.radius + tolerance) return null;
  const inner = shell.radius * Math.cos(2 * angle);
  if (!(absolute + tolerance < inner)) return;
  return {
    center: center.addScaledVector(normal, height),
    radius: Math.sqrt((shell.radius - absolute) * (shell.radius + absolute)),
    minimum: Math.sqrt((inner - absolute) * (inner + absolute)),
  };
}

/** 🌐️ Sections an authenticated generated solid even when its faceted render mesh misses the plane. */
export async function generatedSphereCap(view: SectionView, projection: Matrix4, seed: SectionBody, cavity: SphereCavitySection): Promise<SectionBody | undefined> {
  const { section } = view.model;
  if (!generatedSections.has(cavity) || !section || !view.section || !cavity.shells.length || seed.open.length) return;
  if ((cavity.union || cavity.crossingUnion) && (cavity.crossings?.length || (cavity.union && cavity.crossingUnion))) return;
  const { frame, tolerance } = section;
  const plane = view.section;
  const normal = new Vector3(...frame.normal), origin = new Vector3(...plane.origin);
  const slice = (sphere: SphereCutSphere): SectionDisk | null | undefined => {
    const center = new Vector3(...sphere.center), height = origin.clone().sub(center).dot(normal);
    const absolute = Math.abs(height), margin = Math.max(tolerance, 64 * Number.EPSILON * Math.max(sphere.radius, absolute));
    if (absolute > sphere.radius + margin) return null;
    if (!(absolute < sphere.radius - margin)) {
      if (planeMissesSphereInterior(sphere, plane.origin, plane.normal)) return null;
      const axis = plane.normal.findIndex(value => value !== 0);
      const exactAxis = [...sphere.center, sphere.radius, ...plane.origin, ...plane.normal].every(Number.isFinite)
        && axis >= 0 && plane.normal.every((value, index) => index === axis || value === 0)
        && sphere.center[axis] === 0 && Math.abs(frame.normal[axis]!) === 1
        && frame.normal.every((value, index) => index === axis || value === 0) && absolute < sphere.radius;
      if (exactAxis) {
        const radius = Math.sqrt(sphere.radius - absolute) * Math.sqrt(sphere.radius + absolute);
        if (!(radius > 0) || !Number.isFinite(radius)) return;
        return { center: center.addScaledVector(normal, height), radius };
      }
      const exact = exactSpherePlaneDisk(sphere, plane.origin, plane.normal);
      if (!exact) return;
      const scale = Math.max(...exact.center.map(Math.abs), exact.radius);
      if (tolerance < 16 * Number.EPSILON * scale || exact.radius <= 64 * Number.EPSILON * scale) return;
      return { center: new Vector3(...exact.center), radius: exact.radius };
    }
    return { center: center.addScaledVector(normal, height), radius: Math.sqrt((sphere.radius - absolute) * (sphere.radius + absolute)) };
  };
  const stock = slice(cavity.shells[0]!);
  if (stock === null) return seed.loops.length ? undefined : seed;
  if (!stock) return;
  const tools: SectionDisk[] = [];
  for (const cutter of cavity.crossingUnion ?? cavity.union ?? [...(cavity.crossings ?? []), ...cavity.shells.slice(1)]) {
    if (view.slices.due()) await view.slices.pause();
    const circle = slice(cutter);
    if (circle === undefined) return;
    if (circle) tools.push(circle);
  }
  const independent: SectionDisk[] = [];
  if (cavity.union || cavity.crossingUnion) for (const cutter of cavity.shells.slice(1)) {
    if (view.slices.due()) await view.slices.pause();
    const circle = slice(cutter);
    if (circle === undefined) return;
    if (!circle) continue;
    if (!(circle.center.distanceTo(stock.center) + circle.radius < stock.radius - tolerance)) return;
    for (const other of [...tools, ...independent]) {
      if (view.slices.due()) await view.slices.pause();
      if (!(circle.center.distanceTo(other.center) > circle.radius + other.radius + tolerance)) return;
    }
    independent.push(circle);
  }
  const loops = cavity.crossingUnion && tools.length === 2
    ? await diskDifferencePairUnion(view, projection, stock, [tools[0]!, tools[1]!], normal, tolerance)
    : cavity.union ? await diskDifferenceEnclosedUnion(view, projection, stock, tools, normal, tolerance)
    : await diskDifferenceMultiple(view, projection, stock, tools, normal, tolerance);
  if (!loops) return;
  if (!loops.length) return seed.loops.length ? undefined : seed;
  for (const circle of independent) {
    if (view.slices.due()) await view.slices.pause();
    const u = new Vector3(...frame.u).multiplyScalar(circle.radius), v = new Vector3(...frame.v).multiplyScalar(circle.radius);
    const cap = await sampleDiskCap(view, projection, seed, circle.center, u, v, disk);
    if (!cap?.loops[0]) return;
    loops.push([...cap.loops[0]].reverse());
  }
  if (seed.loops.length) {
    if (!section.bodies.some(body => body === seed)) return;
    const threshold = Math.max(4 * tolerance, stock.radius * (1 - Math.cos(2 * cavity.maxAngle)));
    const partial = seed.loops.length !== loops.length;
    if (partial && (seed.loops.length > loops.length || cavity.crossings?.length || cavity.union || cavity.crossingUnion
      || !tools.every(tool => tool.center.distanceTo(stock.center) + tool.radius < stock.radius - tolerance))) return;
    const unmatched = new Set(partial ? loops : seed.loops);
    for (const loop of partial ? seed.loops : loops) {
      let match: SectionPoint[] | undefined;
      for (const candidate of partial ? loops : unmatched) {
        if (!await loopsAgree(candidate, loop, threshold, view.slices) || !await loopsAgree(loop, candidate, threshold, view.slices)) continue;
        if (match) return;
        match = candidate;
      }
      if (!match || !unmatched.delete(match)) return;
    }
    if (partial && unmatched.has(loops[0]!)) return;
  }
  const lines = loops.flatMap(loop => loop.map((point, index): SectionSegment => [point, loop[(index + 1) % loop.length]!]));
  const triangles = await view.slices.drain(triangulateSectionLoops(frame, tolerance, lines));
  if (triangles.length) return { ...seed, loops, lines, triangles };
}

async function loopsAgree(a: readonly SectionPoint[], b: readonly SectionPoint[], threshold: number, slices: SectionView["slices"]): Promise<boolean> {
  const right = b.map(point => new Vector3(...point)), nearest = new Vector3(), line = new Line3(), current = new Vector3();
  if (a.length * b.length > 1_000_000) return false;
  const limit = threshold * threshold;
  for (const point of a) {
    await slices.tick();
    current.set(...point);
    let matched = false;
    for (const [index, corner] of right.entries()) {
      if (slices.due()) await slices.pause();
      line.set(corner, right[(index + 1) % right.length]!);
      if (line.closestPointToPoint(current, true, nearest).distanceToSquared(current) <= limit) {
        matched = true;
        break;
      }
    }
    if (!matched) return false;
  }
  return true;
}

export async function sphericalCavityCap(view: SectionView, projection: Matrix4, body: CutModelBody, cavity: SphereCavitySection): Promise<SectionBody | undefined> {
  const section = view.model.section;
  if (!section || !view.section || !body.loops.length || body.open.length || body.loops.some(loop => loop.length < 3 || loop.length > 4096)) return;
  const { frame, tolerance } = section;
  const normal = new Vector3(...frame.normal), origin = new Vector3(...view.section.origin);
  const u = new Vector3(...frame.u), v = new Vector3(...frame.v);
  const loops: SectionPoint[][] = [];
  const remaining = new Set(body.loops);
  let first = 0;
  if (cavity.crossingUnion || (cavity.union && cavity.crossings?.length)) return;
  if (cavity.crossings?.length || cavity.union) {
    const stock = sliceDisk(cavity.shells[0]!, origin, normal, cavity.maxAngle, tolerance);
    if (!stock) return;
    const tools = [];
    for (const cutter of cavity.union ?? cavity.crossings ?? []) {
      const sliced = sliceDisk(cutter, origin, normal, cavity.maxAngle, tolerance);
      if (sliced === undefined) return;
      if (sliced) tools.push(sliced);
    }
    const boundaries = cavity.union
      ? await diskDifferenceEnclosedUnion(view, projection, stock, tools, normal, tolerance)
      : tools.length > 1
        ? await diskDifferenceMultiple(view, projection, stock, tools, normal, tolerance)
        : await diskDifference(view, projection, stock, tools[0], normal, tolerance);
    if (!boundaries?.length) return;
    const error = stock.radius - stock.minimum + tools.reduce((sum, tool) => sum + tool.radius - tool.minimum, 0);
    for (const loop of boundaries) {
      let match: SectionPoint[] | undefined;
      for (const coarse of remaining) {
        const threshold = error * 4 + tolerance * 4 + 0.001 * stock.radius;
        if (!(await loopsAgree(coarse, loop, threshold, view.slices) && await loopsAgree(loop, coarse, threshold, view.slices))) continue;
        if (match) return;
        match = coarse;
      }
      if (!match) return;
      remaining.delete(match);
      loops.push(loop);
    }
    first = 1;
  }
  for (let index = first; index < cavity.shells.length; index++) {
    await view.slices.tick();
    const sliced = sliceDisk(cavity.shells[index]!, origin, normal, cavity.maxAngle, tolerance);
    if (sliced === null) continue;
    if (!sliced) return;
    const { center: centre, radius, minimum: inner } = sliced;
    const x = u.clone().multiplyScalar(radius), y = v.clone().multiplyScalar(radius);
    const allowance = tolerance / radius, minimum = inner / radius - allowance;
    const matches = [];
    for (const loop of remaining) {
      await view.slices.tick();
      if (matchingLoop(loop, centre, x, y, disk.midpoint, (s, t) => {
        const radial = Math.hypot(s, t);
        return radial >= minimum && radial <= 1 + allowance;
      })) matches.push(loop);
    }
    if (matches.length !== 1) return;
    const cap = await sampleDiskCap(view, projection, body, centre, x, y, disk);
    if (!cap?.loops[0]) return;
    remaining.delete(matches[0]!);
    loops.push(index === 0 ? cap.loops[0] : cap.loops[0].reverse());
  }
  if (remaining.size || !loops.length) return;
  const lines = loops.flatMap(loop => loop.map((point, index): SectionSegment => [point, loop[(index + 1) % loop.length]!]));
  const triangles = await view.slices.drain(triangulateSectionLoops(frame, tolerance, lines));
  if (triangles.length) return { ...body, loops, lines, triangles };
}
