// 🏷️ The source layer of a drawn glTF object, resolved from the parser JSON so it equals the native decoder's.
/** 🔤️ Longest layer name in characters; longer names are cut on a character boundary. */
export const SOURCE_LAYER_NAME_CHARACTERS = 256;
/** 🗂️ Most layers one scene reports to its guest. */
export const SOURCE_LAYER_LIST_MAXIMUM = 256;
/** 📏️ Most bytes the names of one reported list take as a JSON array without its brackets, so the report fits a retained command. */
export const SOURCE_LAYER_LIST_BYTES = 32_768;

/** 🧾️ The bounded layer list of one decoded scene, in order of first appearance. */
export type SourceLayerList = { layers: string[]; truncated: boolean };

/** 🗂️ The distinct names of `names` up to the first one that exceeds the count or byte bound. */
export function sourceLayerList(names: Iterable<string>): SourceLayerList {
  const layers = new Set<string>();
  const encoder = new TextEncoder();
  let bytes = 0;
  for (const name of names) {
    if (layers.has(name)) continue;
    bytes += encoder.encode(JSON.stringify(name)).length + 1;
    if (layers.size === SOURCE_LAYER_LIST_MAXIMUM || bytes > SOURCE_LAYER_LIST_BYTES) return { layers: [...layers], truncated: true };
    layers.add(name);
  }
  return { layers: [...layers], truncated: false };
}

type Named = { name?: unknown; extras?: unknown };

/** 🧩️ The part of a `GLTFParser` the resolution reads; `gltf.parser` satisfies it. */
export interface SourceLayerParser {
  json: {
    scene?: number;
    scenes?: { nodes?: number[] }[];
    nodes?: (Named & { mesh?: number; children?: number[] })[];
    meshes?: (Named & { primitives: { material?: number }[] })[];
    materials?: Named[];
  };
  associations: { get(key: never): { nodes?: number; primitives?: number } | undefined };
}

export type SourceLayerObject = { parent: SourceLayerObject | null };

const PARENTS = new WeakMap<object, Map<number, number>>();

function layerName(value: unknown): string {
  return typeof value === "string" ? Array.from(value.replace(/\p{Surrogate}/gu, "\uFFFD")).slice(0, SOURCE_LAYER_NAME_CHARACTERS).join("") : "";
}

function nodeParents(json: SourceLayerParser["json"]): Map<number, number> {
  let parents = PARENTS.get(json);
  if (!parents) {
    parents = new Map();
    for (const [index, node] of (json.nodes ?? []).entries()) for (const child of node.children ?? []) parents.set(child, index);
    PARENTS.set(json, parents);
  }
  return parents;
}

/**
 * 🏷️ The source layer of `object`, an object of the parser's loaded scene (not of a clone of it): the nearest node `extras.layer`, the outermost named node below
 * the chain of only children, the mesh name, the material name, else the empty name of the unnamed layer.
 */
export function sourceLayer(parser: SourceLayerParser, object: SourceLayerObject): string {
  let primitive: number | undefined;
  let node: number | undefined;
  for (let current: SourceLayerObject | null = object; current && node === undefined; current = current.parent) {
    const association = parser.associations.get(current as never);
    primitive ??= association?.primitives;
    node = association?.nodes;
  }
  if (node === undefined) return "";
  const { json } = parser;
  const nodes = json.nodes ?? [];
  const parents = nodeParents(json);
  const path: number[] = [];
  for (let current: number | undefined = node; current !== undefined && path.length <= nodes.length; current = parents.get(current)) path.unshift(current);
  for (let index = path.length - 1; index >= 0; index--) {
    const extras = nodes[path[index]!]!.extras;
    const layer = layerName(typeof extras === "object" && extras !== null ? (extras as { layer?: unknown }).layer : undefined);
    if (layer) return layer;
  }
  let siblings = json.scenes?.[json.scene ?? 0]?.nodes?.length ?? nodes.length;
  let onlyChild = true;
  for (const index of path) {
    onlyChild &&= siblings === 1;
    const name = layerName(nodes[index]!.name);
    if (!onlyChild && name) return name;
    siblings = nodes[index]!.children?.length ?? 0;
  }
  const mesh = json.meshes?.[nodes[node]!.mesh ?? -1];
  return layerName(mesh?.name) || layerName(json.materials?.[mesh?.primitives[primitive ?? 0]?.material ?? -1]?.name);
}

/** 🧩️ The part of a loaded scene the layer list walks; `gltf.scene` satisfies it. */
export type SourceLayerScene = { traverse(visit: (object: SourceLayerObject & { isMesh?: boolean; isLine?: boolean }) => void): void };

/** 🏷️ The layer list of every surface and line `scene` draws. */
export function sourceLayerNames(parser: SourceLayerParser, scene: SourceLayerScene): SourceLayerList {
  const names: string[] = [];
  scene.traverse((object) => {
    if (object.isMesh || object.isLine) names.push(sourceLayer(parser, object));
  });
  return sourceLayerList(names);
}
