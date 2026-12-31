/** 🪴️ Redrawing the authored body of a plant: `rebase` swaps solids of `volumes[scale].body` for handcrafted ones and makes every view of them a `body` shape, so the three drawings are the true views of the new solids. Bones, anchors, poses, structure, ids of what is kept and the overall dimensions stay.
 *
 * @see ../kit/🟦️.ts — frames and vectors
 * @see ../../finish-q1.md — what was redrawn and why
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Asset, Shape, Slug, Text, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { solveChain } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { add, cross, dot, facing, local, localDir, mul, square, STAFFAGE, sub, unit, UP, world, type Frame, type Scale, type Vec } from "../kit/🟦️.ts";

export const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
export const v4 = (p: Vec): [number, number, number] => [q4(p[0]), q4(p[1]), q4(p[2])];
const VIEWS = ["elevation", "front", "plan"] as const;
type View = (typeof VIEWS)[number];

/** 🧱️ A new solid with what its drawings need: the world point it is ranked by, the thermal region it paints, and marks drawn over it per view. */
export type Piece = { readonly solid: VolumeSolid; readonly at: Vec; readonly region?: Slug; readonly lift?: number; readonly penMm?: number };

/** ✏️ An unfilled mark in world metres: one line (`points`) or several (`strokes`, as one path), drawn in all three views or in those named, over the piece it belongs to. `carried` writes it in the frame of its bone with the depth it lies at, as a mark on a bone that poses turn must be. */
export type Mark = { readonly id: Slug; readonly bone: Slug; readonly points?: readonly Vec[]; readonly strokes?: readonly { readonly points: readonly Vec[]; readonly closed?: boolean }[]; readonly views?: readonly ("elevation" | "front" | "plan")[]; readonly carried?: boolean; readonly tone?: number; readonly lift?: number; readonly penMm?: number; readonly role?: "texture" | "detail" };

/** 📐️ What one scale of an asset is rebuilt from: `drop` names the solids and shapes that go (by id), `dropShapes` shapes that go while their solids stay, `pieces` come instead, `marks` are drawn over them. */
export type Rebuild = { readonly drop: (id: Slug) => boolean; readonly dropShapes?: (id: Slug) => boolean; readonly pieces: readonly Piece[]; readonly marks?: readonly Mark[]; readonly pens?: Readonly<Record<string, number | null>>; readonly body?: Text; readonly decisions?: Readonly<Record<string, Text>> };

/** 📖️ The asset document of a plant, the frames of its bones in the default pose (the pose every drawing shows; the rest frames where that pose moves nothing) and its file. */
export function openAsset(id: Slug): { readonly path: string; readonly document: { asset: Asset }; readonly asset: Asset; readonly frames: Readonly<Record<Slug, Frame>>; readonly indent: number } {
  const path = join(STAFFAGE, "🗂️catalog/🌳️vegetation", id, "🔣️.json");
  const text = readFileSync(path, "utf8");
  const document = JSON.parse(text) as { asset: Asset };
  const pose = document.asset.poses.find((candidate) => candidate.id === document.asset.presentation.defaultPose);
  const frames = Object.fromEntries(Object.entries(solveChain(document.asset.rig, (pose?.bones ?? {}) as Parameters<typeof solveChain>[1], { x: 0, y: 0, angleDeg: 0 })).map(([bone, solved]) => [bone, solved.frame as Frame]));
  return { path, document, asset: document.asset, frames, indent: /^\{\n( +)"/u.exec(text)?.[1]?.length ?? 2 };
}

/** 🧹️ A document as the catalog writes it: indented, every array of numbers on one line. */
export const tidy = (document: unknown, indent: number): string => `${JSON.stringify(document, null, indent).replace(/"(?:[^"\\]|\\.)*"|\[[\s\d.,eE+\-[\]]*\]/gu, (part) => (part.startsWith("[") ? part.replace(/\s+/gu, "") : part))}\n`;

const nearness = (view: View, p: Vec): number => (view === "elevation" ? -p[2] : view === "front" ? p[0] : p[1]);

/** 🗺️ A world point on the paper of a view in the frame of a bone, as an authored flat shape of that view states it: the side elevation in the bone plane (u, v), the front as (left, up) and the plan as (ahead, left) of the world. */
function flat(view: View, frame: Frame, p: Vec): [number, number] {
  if (view === "front") return [q4(p[2]), q4(p[1])];
  if (view === "plan") return [q4(p[0]), q4(p[2])];
  const l = local(frame, p);
  return [q4(l[0]), q4(l[1])];
}

/** 🔁️ Rewrites the asset: per scale the dropped solids and shapes go and the pieces come as solids, thermal references and `body` shapes of all three views. Running it again gives the same file. */
export function rebase(id: Slug, scales: Partial<Record<Scale, Rebuild>>, more: { readonly summary?: Text; readonly notes?: Text; readonly edit?: (asset: Asset) => void } = {}): void {
  const { path, document, asset, frames, indent } = openAsset(id);
  const open = asset as unknown as { summary: Text; provenance: { notes?: Text }; volumes: Record<string, { body: VolumeSolid[]; thermal: ({ id: Slug; of?: Slug; region?: Slug })[]; decisions: Text[] }>; representations: Record<string, { pens: Record<string, number | null>; geometry: Record<View, Shape[]>; decisions: Record<string, Text> }> };
  for (const [scale, rebuild] of Object.entries(scales)) {
    if (rebuild === undefined) continue;
    const volume = open.volumes[scale]!;
    const made = new Set(rebuild.pieces.map((piece) => piece.solid.id));
    const gone = (name: Slug): boolean => rebuild.drop(name) || made.has(name);
    volume.body = [...volume.body.filter((solid) => !gone(solid.id)), ...rebuild.pieces.map((piece) => piece.solid)];
    volume.thermal = [...volume.thermal.filter((entry) => entry.of === undefined || !gone(entry.of)), ...rebuild.pieces.flatMap((piece) => (piece.region === undefined ? [] : [{ id: `th-${piece.solid.id}`, of: piece.solid.id, region: piece.region }]))];
    if (rebuild.body !== undefined) volume.decisions[0] = rebuild.body;
    const representation = open.representations[scale]!;
    if (rebuild.pens !== undefined) representation.pens = { ...representation.pens, ...rebuild.pens };
    if (rebuild.decisions !== undefined) representation.decisions = { ...representation.decisions, ...rebuild.decisions };
    const marked = new Set((rebuild.marks ?? []).map((mark) => mark.id));
    for (const view of VIEWS) {
      const kept = representation.geometry[view].filter((shape) => !gone(shape.id) && rebuild.dropShapes?.(shape.id) !== true && !marked.has(shape.id) && !(shape.kind === "body" && shape.of.some(gone)));
      const drawn = rebuild.pieces.map((piece): Shape => {
        const { solid } = piece;
        const thin = (solid as { slender?: boolean }).slender === true;
        return { id: solid.id, bone: solid.bone, role: solid.role, z: q4(5 + nearness(view, piece.at) + (piece.lift ?? 0)), filled: !thin, tone: solid.tone, ...(piece.region === undefined ? {} : { region: piece.region }), material: solid.material, ...(piece.penMm === undefined ? {} : { penMm: piece.penMm }), kind: "body", of: [solid.id] } as Shape;
      });
      const lines = (rebuild.marks ?? []).filter((mark) => mark.views === undefined || mark.views.includes(view)).map((mark): Shape => {
        const frame = frames[mark.bone]!;
        const all = mark.strokes ?? [{ points: mark.points ?? [] }];
        const head = { id: mark.id, bone: mark.bone, role: mark.role ?? "texture", z: q4(5 + Math.max(...all.flatMap((stroke) => stroke.points.map((p) => nearness(view, p)))) + (mark.lift ?? 0.02)), filled: false, tone: mark.tone ?? 0.3, ...(mark.penMm === undefined ? {} : { penMm: mark.penMm }) };
        const [first, second, depth] = view === "elevation" ? [0, 1, 2] : view === "front" ? [0, 2, 1] : [1, 2, 0];
        const inBone = all.flatMap((stroke) => stroke.points.map((p) => local(frame, p)));
        const middle = inBone.reduce((sum, p) => sum + p[depth as 0 | 1 | 2], 0) / Math.max(1, inBone.length);
        const on = (p: Vec): [number, number] => { if (mark.carried !== true) return flat(view, frame, p); const l = local(frame, p); return [q4(l[first as 0 | 1 | 2]), q4(l[second as 0 | 1 | 2])]; };
        const solid = mark.carried === true ? { solid: { kind: "extruded", sweep: view === "elevation" ? "w" : view === "front" ? "v" : "u", z0: q4(middle - 0.00075), z1: q4(middle + 0.00075) } } : {};
        if (mark.strokes === undefined) return { ...head, kind: "poly", points: all[0]!.points.map(on), closed: false, ...solid } as Shape;
        return { ...head, kind: "path", d: all.map((stroke) => `${stroke.points.map((p, k) => `${k === 0 ? "M" : "L"} ${on(p).join(" ")}`).join(" ")}${stroke.closed === true ? " Z" : ""}`).join(" "), ...solid } as Shape;
      });
      representation.geometry[view] = [...kept, ...drawn, ...lines];
    }
  }
  if (more.summary !== undefined) open.summary = more.summary;
  if (more.notes !== undefined) open.provenance.notes = more.notes;
  more.edit?.(asset);
  writeFileSync(path, tidy(document, indent));
}

/** 🌀️ A solid of revolution about the world axis from `foot` along the unit `axis`: `profile` is (distance along the axis, radius). */
export function turned(frames: Readonly<Record<Slug, Frame>>, id: Slug, bone: Slug, material: Slug, tone: number, foot: Vec, axis: Vec, profile: readonly (readonly [number, number])[], more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = frames[bone]!;
  return { id, bone, material, role: "body", tone, kind: "revolve", profile: profile.map(([a, r]) => [q4(a), q4(Math.max(r, 0))]), axis: v4(localDir(frame, unit(axis))), origin: v4(local(frame, foot)), ...more } as VolumeSolid;
}

/** 🥚️ An ellipsoid at a world centre with its long axis along `x` and its second along `y`. */
export function egg(frames: Readonly<Record<Slug, Frame>>, id: Slug, bone: Slug, material: Slug, tone: number, centre: Vec, radii: Vec, x: Vec = UP, y: Vec = [1, 0, 0], more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = frames[bone]!;
  const round = Math.abs(radii[0] - radii[1]) < 1e-6 && Math.abs(radii[1] - radii[2]) < 1e-6;
  return { id, bone, material, role: "body", tone, kind: "ellipsoid", radii: v4(radii), transform: { translation: v4(local(frame, centre)), ...(round ? {} : { rotation: facing(frame, x, y) }) }, ...more } as VolumeSolid;
}

/** 🧵️ A round rod through world points with a radius at each. */
export function rod(frames: Readonly<Record<Slug, Frame>>, id: Slug, bone: Slug, material: Slug, tone: number, path: readonly Vec[], radii: readonly number[], more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = frames[bone]!;
  if (path.length === 2) return { id, bone, material, role: "body", tone, kind: "capsule", p0: v4(local(frame, path[0]!)), p1: v4(local(frame, path[1]!)), r0: q4(radii[0]!), r1: q4(radii[1]!), ...more } as VolumeSolid;
  return { id, bone, material, role: "body", tone, kind: "loft", sections: path.map((p, i) => ({ at: v4(local(frame, p)), rx: q4(radii[i]!), ry: q4(radii[i]!) })), capStart: true, capEnd: true, ...more } as VolumeSolid;
}

/** 🍃️ A flat blade as a closed thin polyhedron: `outline` are world points of its rim in order, `thick` its thickness along `normal`. */
export function blade(frames: Readonly<Record<Slug, Frame>>, id: Slug, bone: Slug, material: Slug, tone: number, outline: readonly Vec[], normal: Vec, thick: number, more: Partial<VolumeSolid> = {}): VolumeSolid {
  const frame = frames[bone]!;
  const n = outline.length;
  const centre = mul(outline.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / n);
  const half = mul(unit(normal), thick / 2);
  const vertices = [...outline.map((p) => sub(p, half)), ...outline.map((p) => add(p, half)), sub(centre, half), add(centre, half)].map((p) => v4(local(frame, p)));
  const flip = dot(cross(sub(outline[1]!, outline[0]!), sub(outline[2]!, outline[0]!)), normal) < 0;
  const tri = (a: number, b: number, c: number): [number, number, number] => (flip ? [a, c, b] : [a, b, c]);
  const triangles: [number, number, number][] = [];
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    triangles.push(tri(2 * n, j, i), tri(2 * n + 1, n + i, n + j), tri(i, j, n + j), tri(i, n + j, n + i));
  }
  return { id, bone, material, role: "body", tone, kind: "polyhedron", vertices, triangles, ...more } as VolumeSolid;
}

/** 🎗️ A thin curved strip as a closed polyhedron, written in the frame of its bone: `left` and `right` are its two long edges station by station, `normals` the way its upper face looks at each station, `thick` its thickness. */
export function ribbon(id: Slug, bone: Slug, material: Slug, tone: number, left: readonly Vec[], right: readonly Vec[], normals: readonly Vec[], thick: number, more: Partial<VolumeSolid> = {}): VolumeSolid {
  const n = left.length;
  const half = (j: number): Vec => mul(unit(normals[j]!), thick / 2);
  const vertices = [...left.map((p, j) => sub(p, half(j))), ...right.map((p, j) => sub(p, half(j))), ...left.map((p, j) => add(p, half(j))), ...right.map((p, j) => add(p, half(j)))];
  const [lb, rb, lt, rt] = [0, n, 2 * n, 3 * n];
  const faces: [number, number, number][] = [];
  const quad = (a: number, b: number, c: number, d: number): void => { faces.push([a, b, c], [a, c, d]); };
  for (let j = 0; j + 1 < n; j++) {
    quad(lt + j, lt + j + 1, rt + j + 1, rt + j);
    quad(lb + j, rb + j, rb + j + 1, lb + j + 1);
    quad(lb + j, lb + j + 1, lt + j + 1, lt + j);
    quad(rb + j, rt + j, rt + j + 1, rb + j + 1);
  }
  quad(lb, lt, rt, rb);
  quad(lb + n - 1, rb + n - 1, rt + n - 1, lt + n - 1);
  const volume = faces.reduce((sum, [a, b, c]) => sum + dot(vertices[a]!, cross(vertices[b]!, vertices[c]!)), 0);
  return { id, bone, material, role: "body", tone, kind: "polyhedron", vertices: vertices.map(v4), triangles: volume < 0 ? faces.map(([a, b, c]) => [a, c, b]) : faces, ...more } as VolumeSolid;
}

export { add, cross, dot, local, localDir, mul, square, sub, unit, UP, world };
export type { Frame, Vec };
