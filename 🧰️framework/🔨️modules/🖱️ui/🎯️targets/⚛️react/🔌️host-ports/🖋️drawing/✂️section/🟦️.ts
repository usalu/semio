/** ✂️ The sectioned model of a drawing and the cut faces one camera sees: caps, their hatch and their contours. */
import * as THREE from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { SectionCut, clipSectionSegment, sectionFrame, type SectionBody, type SectionFrame, type SectionPoint, type SectionResult, type SectionSegment, type SectionTriangle } from "../../✂️section-cut/🟦️.ts";
import { touchingSections, uniteSections, type SectionRegion } from "../../🧩️section-union/🟦️.ts";
import { MeshTopologyBuilder } from "../../🕸️mesh-topology/🟦️.ts";
import type { LayerTable } from "../🗂️layers/🟦️.ts";
import { surfaceColor } from "../🎨️paint/🟦️.ts";
import type { Body, DrawingModel, Primitive } from "../🧊️model/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";
import type { TextureMeans } from "../🧵️textures/🟦️.ts";

export type IconRenderSection = NonNullable<IconRenderRequest["section"]>;

/** 📏️ Distance between hatch lines on the sheet. */
export const HATCH_SPACING_MILLIMETRES = 1.5;
/** 🪡️ Hatch stroke width in pixels at 96 dpi. */
export const HATCH_WIDTH = 0.75;
/** 🧭️ The angles of the hatch patterns, counter-clockwise on the sheet. */
export const HATCH_ANGLES: Record<IconRenderSection["hatch"], readonly number[]> = { none: [], solid: [], lines: [45], cross: [45, 135] };

const TOPOLOGY_BUDGET = 1024;

type SectionMember = SectionBody & { readonly slot: number; readonly material: number };

export interface RefinedSectionBody extends SectionBody {
  readonly appearance?: Pick<SectionMember, "slot" | "material">;
}

/** 🗡️ What the cut of a model added to it: which triangles lie along the plane and the cut face of every body. */
export interface ModelSection {
  readonly tolerance: number;
  readonly frame: SectionFrame;
  readonly crossed: Uint8Array;
  readonly bodies: readonly SectionMember[];
  /** 🧩️ United areas by the bodies that share them. */
  readonly united: Map<string, SectionRegion[]>;
}

/** 🍰️ What is drawn of one cut body, or of several that touch and look the same: its areas, their contours and what occludes. */
export interface CutFace {
  readonly target: number;
  readonly ink: string;
  readonly opacity: number;
  readonly shown: boolean;
  readonly regions: readonly SectionRegion[];
  readonly lines: readonly SectionSegment[];
  readonly triangles: readonly SectionTriangle[];
}

const SECTIONS = new WeakMap<DrawingModel, { readonly key: string; readonly model: DrawingModel }>();

async function cut(plane: IconRenderSection, model: DrawingModel, slices: Slices): Promise<SectionResult> {
  const owners = new Int32Array(model.count);
  for (const [body, { faces }] of model.bodies.entries()) for (const face of faces) owners[face] = body;
  const job = new SectionCut(plane, model.corners, owners);
  for (;;) {
    await slices.tick();
    const step = job.step();
    if (step.state === "finished") return step.result;
  }
}

/** 🏚️ The model without the removed half space, welded anew; one section per model is kept. */
export async function sectionModel(model: DrawingModel, plane: IconRenderSection, slices: Slices): Promise<DrawingModel> {
  const key = JSON.stringify([plane.origin, plane.normal]);
  const known = SECTIONS.get(model);
  if (known?.key === key) return known.model;
  const result = await cut(plane, model, slices);
  const count = result.sources.length;
  const owners = new Int32Array(model.count);
  for (const [body, { faces }] of model.bodies.entries()) for (const face of faces) owners[face] = body;
  const normals = new Float64Array(count * 3), slots = new Int32Array(count), materials = new Int32Array(count);
  const tints: DrawingModel["tints"] = [];
  const sources = model.textureBasis ? new Int32Array(count) : undefined;
  const builders = model.bodies.map(() => ({ builder: new MeshTopologyBuilder(), faces: [] as number[] }));
  const at = (face: number, corner: number): SectionPoint => {
    const offset = face * 9 + corner * 3;
    return [result.corners[offset]!, result.corners[offset + 1]!, result.corners[offset + 2]!];
  };
  for (let face = 0; face < count; face++) {
    if (slices.due()) await slices.pause();
    const source = result.sources[face]!;
    if (sources) sources[face] = model.textureBasis!.sources?.[source] ?? source;
    normals.set(model.normals.subarray(source * 3, source * 3 + 3), face * 3);
    slots[face] = model.slots[source]!;
    materials[face] = model.materials[source]!;
    if (model.tints[source]) tints[face] = model.tints[source];
    const body = builders[owners[source]!]!;
    body.faces.push(face);
    body.builder.add([at(face, 0), at(face, 1), at(face, 2)]);
  }
  const bodies: Body[] = [];
  for (const { builder, faces } of builders) {
    await slices.tick();
    let topology = builder.step(TOPOLOGY_BUDGET);
    while (!topology) {
      await slices.tick();
      topology = builder.step(TOPOLOGY_BUDGET);
    }
    bodies.push({ topology, faces: Int32Array.from(faces) });
  }
  const lines: DrawingModel["lines"] = [];
  for (const { points, slot } of model.lines) {
    if (slices.due()) await slices.pause();
    const kept = clipSectionSegment(plane, result.tolerance, points[0], points[1]);
    if (kept) lines.push({ points: kept, slot });
  }
  const section: ModelSection = {
    tolerance: result.tolerance,
    frame: sectionFrame(plane),
    united: new Map(),
    crossed: result.crossed,
    bodies: result.bodies.map((body) => ({ ...body, slot: model.slots[body.face]!, material: model.materials[body.face]! })),
  };
  const textureBasis = model.textureBasis && { indices: model.textureBasis.indices, corners: model.textureBasis.corners, sources: sources! };
  const sectioned: DrawingModel = { count, corners: result.corners, normals, slots, materials, tints, bodies, lines, section, textureBasis };
  SECTIONS.set(model, { key, model: sectioned });
  return sectioned;
}

/** 🍽️ The cut faces of a model on their target layers; touching or overlapping bodies of one layer, ink and opacity are one face, as are the touching parts of one body. */
export async function cutFaces(model: DrawingModel, primitives: readonly Primitive[], layers: LayerTable, textures: TextureMeans, plane: IconRenderSection, fill: string | undefined, slices: Slices, refined?: ReadonlyMap<number, RefinedSectionBody>): Promise<CutFace[]> {
  const { bodies, frame, tolerance, united } = model.section!;
  const present = new Set<number>();
  const candidates = bodies.map(body => {
    present.add(body.body);
    const analytic = refined?.get(body.body);
    return analytic ? { ...analytic, ...(analytic.appearance ?? { slot: body.slot, material: body.material }) } : body;
  });
  for (const analytic of refined?.values() ?? []) {
    if (analytic.appearance && !present.has(analytic.body)) candidates.push({ ...analytic, ...analytic.appearance });
  }
  const looks: Pick<CutFace, "target" | "ink" | "opacity" | "shown">[] = [];
  const members: SectionMember[] = [];
  for (const body of candidates) {
    if (!body.loops.length && !body.lines.length && !body.open.length && !body.triangles.length) continue;
    if (slices.due()) await slices.pause();
    const placement = layers.place(primitives[body.slot]!.layer);
    if (!placement) continue;
    const source = (primitives[body.slot]!.object as THREE.Mesh).material;
    const material = Array.isArray(source) ? source[body.material] : source;
    const own = placement.fillColor ?? fill, mean = textures[body.slot]?.[body.material];
    let surface = (material as THREE.MeshStandardMaterial | undefined)?.color;
    if (mean) surface = new THREE.Color(...mean).multiply(surface ?? new THREE.Color(1, 1, 1));
    const ink = `#${new THREE.Color(plane.fill ?? halfColor(`#${(own ? new THREE.Color(own) : (surface ?? new THREE.Color(1, 1, 1))).getHexString()}`)).getHexString()}`;
    looks.push({ target: placement.target, ink, opacity: (material ? surfaceColor(material).opacity : 1) * placement.opacity, shown: material?.visible === true });
    members.push(body);
  }
  const faces: CutFace[] = [];
  for (const group of await slices.drain(touchingSections(frame, tolerance, members, looks.map((look) => Object.values(look).join("|"))))) {
    if (slices.due()) await slices.pause();
    const together = group.map((index) => members[index]!), look = looks[group[0]!]!, { loops, lines } = together[0]!;
    const triangles = together.flatMap((body) => body.triangles);
    if (together.length === 1 && loops.length < 2) {
      faces.push({ ...look, regions: loops.length ? [loops] : [], lines, triangles });
      continue;
    }
    const key = together.map(({ body }) => body).join();
    const cacheable = !together.some(({ body }) => refined?.has(body));
    let regions = cacheable ? united.get(key) : undefined;
    if (!regions) {
      regions = await slices.drain(uniteSections(frame, tolerance, together));
      if (cacheable) united.set(key, regions);
    }
    const contours = regions.flatMap((region) => region.flatMap((loop) => loop.map((point, index): SectionSegment => [point, loop[(index + 1) % loop.length]!])));
    faces.push({ ...look, regions, lines: [...contours, ...together.flatMap(({ open }) => open)], triangles });
  }
  return faces;
}

/** 👁️ Whether the camera looks at the cut face, that is from the removed side. */
export function seesSection(camera: THREE.Camera, plane: IconRenderSection): boolean {
  const { normal, distance } = sectionFrame(plane);
  camera.updateMatrixWorld(true);
  if ((camera as THREE.PerspectiveCamera).isPerspectiveCamera) return distance(camera.getWorldPosition(new THREE.Vector3()).toArray()) > 0;
  return camera.getWorldDirection(new THREE.Vector3()).dot(new THREE.Vector3(...normal)) < -1e-6;
}

/** 🌚️ An sRGB colour with every channel halved. */
export function halfColor(hex: string): string {
  return `#${[1, 3, 5].map((at) => (Number.parseInt(hex.slice(at, at + 2), 16) >> 1).toString(16).padStart(2, "0")).join("")}`;
}
