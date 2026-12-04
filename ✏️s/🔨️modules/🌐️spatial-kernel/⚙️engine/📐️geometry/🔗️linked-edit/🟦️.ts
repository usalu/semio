/** 🔗️ Linked editing in a model space (`✏️s/🔌️plugins/📐️cad/AGENTS.md`, `## ModelSpace`): an edited primitive edits every primitive with the same hash in every linked model; models the edit cannot be carried into are reported as no longer linked. Twin of the Rust inference `linked-edit` (`🧬️schema/💡️inferences/🔗️linked-edit/🦀️.rs` of the cad standard); shared cases: `🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json`. */
import type { Vec3 } from "@semio-tech/framework-3d-js";
import type { GeometryPrimitiveHash, KernelTopologyKind, FaceRecord, VertexRecord } from "../🟦️.ts";
import { localizedLabel, type LocalizedLabel } from "../🏷️localized-label/🟦️.ts";
import { Model, hashModelPrimitives } from "../🧊️model/🟦️.ts";
import type { ModelSpace } from "../🌌️model-space/🟦️.ts";

/** 🚨️ Notice code of a model the edit could not be carried into. */
export const MODELS_UNLINKED_CODE = "cad.link.models-unlinked";

/** 🧱️ The topology kinds that are hashed and linked. */
export const LINKED_KINDS = ["vertex", "edge", "wire", "face", "shell", "solid"] as const satisfies readonly KernelTopologyKind[];
type LinkedKind = (typeof LINKED_KINDS)[number];
type Table = Readonly<Record<string, GeometryPrimitiveHash>>;

/** ✏️ A geometry edit event; the read side (hashes, links) is derived from the edited models. */
export type GeometryEdit = { readonly kind: "translatePrimitive"; readonly primitiveId: string; readonly delta: Vec3 };

export interface LinkedPrimitive {
  readonly modelId: string;
  readonly primitiveId: string;
  readonly kind: LinkedKind;
}

/** ⚠️ `modelId` could not follow the edit made in `originModelId`: it is no longer linked. */
export interface UnlinkWarning {
  readonly code: typeof MODELS_UNLINKED_CODE;
  readonly originModelId: string;
  readonly modelId: string;
  readonly primitiveIds: readonly string[];
  readonly message: LocalizedLabel;
}

export interface LinkedEditOutcome {
  readonly edited: readonly LinkedPrimitive[];
  readonly warnings: readonly UnlinkWarning[];
}

/** 📣️ The bilingual notice that `modelId` is no longer linked to `originModelId`; twin of the Rust fault notice `cad.link.models-unlinked`. */
export function modelsUnlinkedNotice(originModelId: string, modelId: string): LocalizedLabel {
  return localizedLabel(
    `This edit in "${originModelId}" cannot be carried into "${modelId}": the models are no longer linked.`,
    `Diese Änderung in "${originModelId}" kann nicht in "${modelId}" übernommen werden: Die Modelle sind nicht mehr verknüpft.`,
  );
}

const tableOf = (model: Model, kind: LinkedKind): Readonly<Record<string, { readonly id: string }>> => ({ vertex: model.vertices, edge: model.edges, wire: model.wires, face: model.faces, shell: model.shells, solid: model.solids })[kind];

/** 🔍️ The kind of primitive `id` names in `model`. */
export function linkedKindOf(model: Model, id: string): LinkedKind | null {
  return LINKED_KINDS.find((kind) => id in tableOf(model, kind)) ?? null;
}

/** 🌳 Ids of the vertices `id` is built from (itself for a vertex); empty when `id` names no primitive. */
export function primitiveVertexIds(model: Model, id: string): readonly string[] {
  const found = new Set<string>();
  const walk = (kind: LinkedKind, current: string): void => {
    if (kind === "vertex") found.add(current);
    else if (kind === "edge") for (const vertex of model.edges[current]?.vertexIds ?? []) found.add(vertex);
    else if (kind === "wire") for (const edge of model.wires[current]?.edgeIds ?? []) walk("edge", edge);
    else if (kind === "face") for (const wire of model.faces[current]?.wireIds ?? []) walk("wire", wire);
    else if (kind === "shell") for (const face of model.shells[current]?.faceIds ?? []) walk("face", face);
    else for (const shell of model.solids[current]?.shellIds ?? []) walk("shell", shell);
  };
  const kind = linkedKindOf(model, id);
  if (kind) walk(kind, id);
  return [...found].sort();
}

/** 🔄️ Copies `faceIds` with their whole subtree into a new model; ids get `prefix`, scalars are untouched, so every copy has the hash of its source. */
export function transferPrimitives(source: Model, faceIds: readonly string[], prefix: string): Model {
  const target = new Model();
  const rename = (id: string): string => `${prefix}${id}`;
  const faces = faceIds.map((id) => source.faces[id]).filter((face): face is FaceRecord => face !== undefined);
  const wireIds = new Set(faces.flatMap((face) => face.wireIds));
  const edgeIds = new Set([...wireIds].flatMap((id) => source.wires[id]?.edgeIds ?? []));
  const vertexIds = new Set([...edgeIds].flatMap((id) => source.edges[id]?.vertexIds ?? []));
  for (const id of Object.keys(source.vertices).filter((candidate) => vertexIds.has(candidate))) target.vertices[rename(id)] = { ...source.vertices[id]!, id: rename(id) } as VertexRecord;
  for (const id of Object.keys(source.edges).filter((candidate) => edgeIds.has(candidate))) target.edges[rename(id)] = { ...source.edges[id]!, id: rename(id), vertexIds: source.edges[id]!.vertexIds.map(rename) } as Model["edges"][string];
  for (const id of Object.keys(source.wires).filter((candidate) => wireIds.has(candidate))) target.wires[rename(id)] = { id: rename(id), edgeIds: source.wires[id]!.edgeIds.map(rename) } as Model["wires"][string];
  for (const face of faces) target.faces[rename(face.id)] = { ...face, id: rename(face.id), wireIds: face.wireIds.map(rename) } as FaceRecord;
  target.bump();
  return target;
}

function wireVertexChain(model: Model, wireId: string): string[] {
  const chain: string[] = [];
  for (const edgeId of model.wires[wireId]?.edgeIds ?? []) {
    const [first, second] = model.edges[edgeId]?.vertexIds ?? [];
    if (first === undefined || second === undefined) continue;
    const last = chain[chain.length - 1];
    if (last === undefined) chain.push(first, second);
    else if (last === first) chain.push(second);
    else if (last === second) chain.push(first);
    else chain.push(first, second);
  }
  if (chain.length > 1 && chain[0] === chain[chain.length - 1]) chain.pop();
  return chain;
}

function refitPlanes(model: Model, moved: ReadonlySet<string>): void {
  for (const face of Object.values(model.faces)) {
    const wireId = face.wireIds[0];
    if (wireId === undefined || face.surface?.kind !== "plane") continue;
    const ids = wireVertexChain(model, wireId);
    const chain = ids.map((id) => model.vertices[id]?.position).filter((position): position is Vec3 => position !== undefined);
    if (!ids.some((id) => moved.has(id)) || chain.length < 3) continue;
    const origin = [0, 1, 2].map((axis) => chain.reduce((sum, point) => sum + point[axis]!, 0) / chain.length) as unknown as Vec3;
    const newell = [0, 0, 0];
    chain.forEach((current, index) => {
      const next = chain[(index + 1) % chain.length]!;
      newell[0]! += (current[1] - next[1]) * (current[2] + next[2]);
      newell[1]! += (current[2] - next[2]) * (current[0] + next[0]);
      newell[2]! += (current[0] - next[0]) * (current[1] + next[1]);
    });
    const length = Math.hypot(newell[0]!, newell[1]!, newell[2]!);
    if (length <= 1e-12) continue;
    const old = face.surface.normal;
    const sign = newell[0]! * old[0] + newell[1]! * old[1] + newell[2]! * old[2] < 0 ? -1 : 1;
    model.faces[face.id] = { ...face, surface: { kind: "plane", origin, normal: newell.map((component) => (sign * component) / length) as unknown as Vec3 } };
  }
}

function sharesAHash(left: Readonly<Record<string, Table>>, right: Readonly<Record<string, Table>>): boolean {
  return LINKED_KINDS.some((kind) => {
    const known = new Set(Object.values(left[kind] ?? {}));
    return Object.values(right[kind] ?? {}).some((hash) => known.has(hash));
  });
}

function isDerivableContainer(model: Model, before: Readonly<Record<string, Table>>, originBefore: Readonly<Record<string, Table>>, kind: LinkedKind, id: string): boolean {
  const known = (kindName: LinkedKind, ids: readonly string[]): boolean => ids.every((child) => Object.values(originBefore[kindName] ?? {}).includes(before[kindName]?.[child] as GeometryPrimitiveHash));
  const shellLinked = (shellId: string): boolean => known("face", model.shells[shellId]?.faceIds ?? ["~"]);
  if (kind === "shell") return shellLinked(id);
  if (kind === "solid") return (model.solids[id]?.shellIds ?? ["~"]).every((shell) => known("shell", [shell]) || shellLinked(shell));
  return false;
}

function unlinkedPrimitiveIds(model: Model, originBefore: Readonly<Record<string, Table>>, originAfter: Readonly<Record<string, Table>>, before: Readonly<Record<string, Table>>, after: Readonly<Record<string, Table>>): string[] {
  const ids: string[] = [];
  for (const kind of LINKED_KINDS) {
    const outcomes = new Map<string, Set<string>>();
    for (const [id, hash] of Object.entries(originBefore[kind] ?? {})) outcomes.set(hash, (outcomes.get(hash) ?? new Set()).add(originAfter[kind]?.[id] ?? ""));
    for (const [id, hash] of Object.entries(before[kind] ?? {})) {
      const now = after[kind]?.[id] ?? "";
      const known = outcomes.get(hash);
      if (known ? !known.has(now) : now !== hash && !isDerivableContainer(model, before, originBefore, kind, id)) ids.push(id);
    }
  }
  return ids;
}

/** 🔗️ Applies `edit` in `originModelId` and in every linked model's primitives with the same hash, refits the planar faces the edit moved, and reports each linked model the edit could not be carried into (the primitive has no equal-hash counterpart there, primitives of that model without a counterpart in the origin changed unless they are shells or solids composed only of linked primitives, or equal-hash primitives diverged). Models sharing geometry records are edited once. */
export function applyLinkedEdit(space: ModelSpace, originModelId: string, edit: GeometryEdit): LinkedEditOutcome {
  const origin = space.get(originModelId);
  if (!origin) throw new Error(`applyLinkedEdit: unknown model ${originModelId}`);
  const modelIds = Object.keys(space.models);
  const before = Object.fromEntries(modelIds.map((id) => [id, hashModelPrimitives(space.models[id]!) as Readonly<Record<string, Table>>]));
  const kind = linkedKindOf(origin, edit.primitiveId);
  const hash = kind ? before[originModelId]![kind]?.[edit.primitiveId] : undefined;
  if (!kind || !hash) throw new Error(`applyLinkedEdit: unknown primitive ${edit.primitiveId}`);
  const edited: LinkedPrimitive[] = [];
  const matched: Record<string, number> = {};
  const movedIds = new Map<Readonly<Record<string, VertexRecord>>, Set<string>>();
  for (const modelId of modelIds) {
    const model = space.models[modelId]!;
    const ids = Object.entries(before[modelId]![kind] ?? {}).filter(([, candidate]) => candidate === hash).map(([id]) => id).sort();
    matched[modelId] = ids.length;
    edited.push(...ids.map((primitiveId) => ({ modelId, primitiveId, kind })));
    const vertexIds = new Set(ids.flatMap((id) => primitiveVertexIds(model, id)));
    const done = movedIds.get(model.vertices) ?? new Set<string>();
    movedIds.set(model.vertices, done);
    for (const id of vertexIds) {
      if (done.has(id)) continue;
      done.add(id);
      const vertex = model.vertices[id]!;
      model.vertices[id] = { ...vertex, position: [vertex.position[0] + edit.delta[0], vertex.position[1] + edit.delta[1], vertex.position[2] + edit.delta[2]] };
    }
    refitPlanes(model, vertexIds);
    model.bump();
  }
  const after = Object.fromEntries(modelIds.map((id) => [id, hashModelPrimitives(space.models[id]!) as Readonly<Record<string, Table>>]));
  const warnings: UnlinkWarning[] = [];
  for (const modelId of modelIds.filter((id) => id !== originModelId)) {
    if (!sharesAHash(before[originModelId]!, before[modelId]!)) continue;
    const primitiveIds = unlinkedPrimitiveIds(space.models[modelId]!, before[originModelId]!, after[originModelId]!, before[modelId]!, after[modelId]!);
    if (matched[modelId] === 0 || primitiveIds.length > 0) warnings.push({ code: MODELS_UNLINKED_CODE, originModelId, modelId, primitiveIds, message: modelsUnlinkedNotice(originModelId, modelId) });
  }
  space.bump();
  return { edited, warnings };
}
