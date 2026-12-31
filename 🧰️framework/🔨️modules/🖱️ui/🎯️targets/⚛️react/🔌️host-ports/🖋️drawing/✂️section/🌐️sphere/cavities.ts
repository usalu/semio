/** 🫧️ Refines corroborating section loops on the closed shells of a spherical difference. */
import { Vector3, type Matrix4 } from "three";
import { triangulateSectionLoops, type SectionBody, type SectionPoint, type SectionSegment } from "../../../✂️section-cut/🟦️.ts";
import type { SphereCutSphere } from "../../../🔪️solid-cut/🌐️sphere-cut/🟦️.ts";
import { matchingLoop, sampleDiskBoundary, type CutModelBody, type SectionView } from "../📐️conic/🟦️.ts";

export interface SphereCavitySection {
  readonly shells: readonly SphereCutSphere[];
  readonly maxAngle: number;
  readonly crossings?: readonly SphereCutSphere[];
  readonly union?: readonly [SphereCutSphere, SphereCutSphere];
  readonly crossingUnion?: readonly [SphereCutSphere, SphereCutSphere];
}

const disk = { min: -1, max: 1, midpoint: [0, 0] } as const;
const generated = new WeakSet<SphereCavitySection>();

/** 🪪️ Retains immutable geometry from the sphere-cut producer as a generated section source. */
export function registerGeneratedSphereSection(section: SphereCavitySection): SphereCavitySection {
  const copy = (sphere: SphereCutSphere): SphereCutSphere => Object.freeze({ center: Object.freeze([...sphere.center]) as unknown as SphereCutSphere["center"], radius: sphere.radius });
  const pair = (spheres: readonly [SphereCutSphere, SphereCutSphere]) => Object.freeze([copy(spheres[0]), copy(spheres[1])] as const);
  const result: SphereCavitySection = Object.freeze({
    shells: Object.freeze(section.shells.map(copy)), maxAngle: section.maxAngle,
    ...(section.crossings === undefined ? {} : { crossings: Object.freeze(section.crossings.map(copy)) }),
    ...(section.union === undefined ? {} : { union: pair(section.union) }),
    ...(section.crossingUnion === undefined ? {} : { crossingUnion: pair(section.crossingUnion) }),
  });
  generated.add(result);
  return result;
}

/** 🔒️ Only a stock sphere and disjoint, strictly enclosed cavities admit complete circular loops. */
async function simpleSphereCavitySection(section: SphereCavitySection, slices: SectionView["slices"]): Promise<boolean> {
  if (section.union !== undefined || section.crossingUnion !== undefined || section.crossings?.length || !section.shells.length ||
      !(section.maxAngle > 0 && section.maxAngle < Math.PI / 4)) return false;
  const [stock, ...cavities] = section.shells;
  if (!section.shells.every(sphere => sphere.center.length === 3 && sphere.center.every(Number.isFinite) && Number.isFinite(sphere.radius) && sphere.radius > 0)) return false;
  const distance = (a: SphereCutSphere, b: SphereCutSphere) => Math.hypot(...a.center.map((value, index) => value - b.center[index]!));
  const margin = (a: SphereCutSphere, b: SphereCutSphere) => 64 * Number.EPSILON * Math.max(1, a.radius, b.radius, ...a.center.map(Math.abs), ...b.center.map(Math.abs));
  for (const [index, cavity] of cavities.entries()) {
    if (slices.due()) await slices.pause();
    if (!(distance(stock!, cavity) + cavity.radius < stock!.radius - margin(stock!, cavity))) return false;
    for (let other = 0; other < index; other++) {
      if (slices.due()) await slices.pause();
      const sphere = cavities[other]!;
      if (!(distance(cavity, sphere) > cavity.radius + sphere.radius + margin(cavity, sphere))) return false;
    }
  }
  return true;
}

export async function sphericalCavityCap(view: SectionView, projection: Matrix4, body: CutModelBody, cavity: SphereCavitySection): Promise<SectionBody | undefined> {
  const section = view.model.section;
  if (!section || !view.section || !body.loops.length || body.open.length || body.loops.some(loop => loop.length < 3 || loop.length > 4096) || !await simpleSphereCavitySection(cavity, view.slices)) return;
  const { frame, tolerance } = section;
  const normal = new Vector3(...frame.normal), origin = new Vector3(...view.section.origin);
  const u = new Vector3(...frame.u), v = new Vector3(...frame.v);
  const loops: SectionPoint[][] = [];
  const remaining = new Set(body.loops);
  for (const [index, shell] of cavity.shells.entries()) {
    await view.slices.tick();
    const centre = new Vector3(...shell.center);
    const height = origin.clone().sub(centre).dot(normal), absolute = Math.abs(height);
    if (absolute > shell.radius + tolerance) continue;
    const inset = shell.radius * Math.cos(2 * cavity.maxAngle);
    if (!(absolute + tolerance < inset)) return;
    const inner = Math.sqrt((inset - absolute) * (inset + absolute));
    const radius = Math.sqrt((shell.radius - absolute) * (shell.radius + absolute));
    centre.addScaledVector(normal, height);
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
    const loop = await sampleDiskBoundary(view, projection, centre, x, y, disk);
    if (!loop) return;
    remaining.delete(matches[0]!);
    loops.push(index === 0 ? loop : loop.reverse());
  }
  if (remaining.size || !loops.length) return;
  return capFromLoops(view, body, section, loops);
}

/** 🪺️ Refines a generated cavity section only after its complete mesh contours corroborate it. */
export async function generatedSphereCap(view: SectionView, projection: Matrix4, body: CutModelBody, cavity: SphereCavitySection): Promise<SectionBody | undefined> {
  if (!generated.has(cavity)) return;
  return sphericalCavityCap(view, projection, body, cavity);
}

async function capFromLoops(view: SectionView, body: SectionBody, section: NonNullable<SectionView["model"]["section"]>, loops: SectionPoint[][]): Promise<SectionBody | undefined> {
  const lines: SectionSegment[] = [];
  for (const loop of loops) {
    for (const [index, point] of loop.entries()) {
      if (view.slices.due()) await view.slices.pause();
      lines.push([point, loop[(index + 1) % loop.length]!]);
    }
  }
  const triangles = await view.slices.drain(triangulateSectionLoops(section.frame, section.tolerance, lines));
  if (triangles.length) return { ...body, loops, lines, triangles };
}
