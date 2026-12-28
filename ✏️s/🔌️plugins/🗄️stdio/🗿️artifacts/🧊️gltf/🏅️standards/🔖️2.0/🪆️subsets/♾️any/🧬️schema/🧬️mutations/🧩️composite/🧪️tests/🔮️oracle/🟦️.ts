/** 🔮️ What three.js and @gltf-transform answer for the composite cases of `🧫️fixtures`.
 * @see https://gltf-transform.dev
 * @see https://threejs.org/docs/ */
import { Document, NodeIO, type Node, type Property } from "@gltf-transform/core";
import { ALL_EXTENSIONS } from "@gltf-transform/extensions";
import { mergeDocuments, prune, unpartition } from "@gltf-transform/functions";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import * as THREE from "three";

type Json = Record<string, any>;
export type Fixture = { documents: Record<string, Json>; png: string; hierarchy: Json[]; models: Json[]; shapes: Json[] };

const examples = join(import.meta.dir, "../../../../../📚️examples");
const folders: Record<string, string> = { "furnished-room": "🛋️furnished-room", "figure-skin": "🦴️figure-skin", "lights-cameras": "💡️lights-cameras", "material-balls": "⚪️material-balls" };
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS);

const read = async (fixture: Fixture, model: string): Promise<Document> =>
  model in folders
    ? io.readBinary(readFileSync(join(examples, folders[model]!, "🖼️assets", `🧊️${model}.glb`)))
    : io.readJSON({ json: structuredClone(fixture.documents[model]) as never, resources: {} });

/** 🧮️ The facts of a glTF JSON document that both implementations state. */
export const summary = (json: Json): Json => {
  const list = (name: string): Json[] => json[name] ?? [];
  const materialName = (index: number) => list("materials")[index]?.name ?? null;
  return {
    nodes: list("nodes").length,
    meshes: list("meshes").length,
    materials: list("materials").length,
    images: list("images").length,
    accessors: list("accessors").length,
    cameras: list("cameras").length,
    skins: list("skins").length,
    animations: list("animations").length,
    channels: list("animations").reduce((sum, animation) => sum + animation.channels.length, 0),
    lights: json.extensions?.KHR_lights_punctual?.lights?.length ?? 0,
    triangles: list("nodes").reduce((sum, node) => sum + (node.mesh === undefined ? 0 : list("meshes")[node.mesh]!.primitives.reduce((count: number, primitive: Json) => count + list("accessors")[primitive.indices ?? primitive.attributes.POSITION]!.count / 3, 0)), 0),
    variants: list("meshes").flatMap((mesh) => mesh.primitives.flatMap((primitive: Json) => (primitive.extensions?.KHR_materials_variants?.mappings ?? []).map((mapping: Json) => materialName(mapping.material)))),
  };
};

const subtree = (node: Node): Node[] => [node, ...node.listChildren().flatMap(subtree)];

const remove = async (document: Document, names: string[]): Promise<void> => {
  const root = document.getRoot();
  const dead = new Set(root.listNodes().filter((node) => names.includes(node.getName())).flatMap(subtree));
  for (const skin of root.listSkins()) if (skin.listJoints().some((joint) => dead.has(joint))) skin.dispose();
  for (const animation of root.listAnimations()) {
    for (const channel of animation.listChannels()) if (dead.has(channel.getTargetNode()!)) channel.dispose();
    const used = new Set(animation.listChannels().map((channel) => channel.getSampler()));
    for (const sampler of animation.listSamplers()) if (!used.has(sampler)) sampler.dispose();
    if (animation.listChannels().length === 0) animation.dispose();
  }
  const alive = root.listNodes().filter((node) => !dead.has(node));
  const lightOf = (node: Node) => node.getExtension("KHR_lights_punctual") as Property | null;
  const lights = [...dead].map(lightOf).filter((light) => light !== null && !alive.some((node) => lightOf(node) === light));
  const meshes = new Set(alive.map((node) => node.getMesh()));
  for (const node of dead) {
    for (const primitive of meshes.has(node.getMesh()) ? [] : (node.getMesh()?.listPrimitives() ?? [])) {
      const variants = primitive.getExtension("KHR_materials_variants") as (Property & { listMappings(): Property[] }) | null;
      for (const mapping of variants?.listMappings() ?? []) mapping.dispose();
      variants?.dispose();
    }
    node.dispose();
  }
  for (const light of lights) light!.dispose();
  await document.transform(prune({ keepLeaves: true, keepAttributes: true, keepIndices: true, keepSolidTextures: true }));
};

const write = async (document: Document): Promise<Json> => (await io.writeJSON(document)).json as never;

const copies = (facts: Json, json: Json, names: string[]): Json => {
  const objects = (json.nodes as Json[]).map((node) => {
    const object = new THREE.Object3D();
    object.userData = { mesh: node.mesh };
    object.name = node.name;
    return object;
  });
  (json.nodes as Json[]).forEach((node, index) => (node.children ?? []).forEach((child: number) => objects[index]!.add(objects[child]!)));
  const added: THREE.Object3D[] = [];
  for (const name of names) objects.find((object) => object.name === name)!.clone(true).traverse((object) => added.push(object));
  const triangles = added.reduce((sum, object) => sum + (object.userData.mesh === undefined ? 0 : json.meshes[object.userData.mesh].primitives.reduce((count: number, primitive: Json) => count + json.accessors[primitive.indices].count / 3, 0)), 0);
  return { ...facts, nodes: facts.nodes + added.length, triangles: facts.triangles + triangles };
};

/** 🧱️ The summary after a model case. */
export const model = async (fixture: Fixture, row: Json): Promise<Json> => {
  const document = await read(fixture, row.model);
  if (row.operation === "delete") {
    await remove(document, row.nodes);
    return summary(await write(document));
  }
  if (row.operation === "duplicate") {
    const json = await write(document);
    return copies(summary(json), json, row.nodes);
  }
  const source = await read(fixture, row.source);
  const target = document.getRoot().getDefaultScene() ?? document.getRoot().listScenes()[0]!;
  const before = document.getRoot().listScenes();
  mergeDocuments(document, source);
  for (const scene of document.getRoot().listScenes()) {
    if (before.includes(scene)) continue;
    for (const child of scene.listChildren()) target.addChild(child);
    scene.dispose();
  }
  await document.transform(unpartition());
  return summary(await write(document));
};

const object = (node: Json): THREE.Object3D => {
  const result = new THREE.Object3D();
  result.name = node.name;
  result.position.fromArray(node.translation ?? [0, 0, 0]);
  result.quaternion.fromArray(node.rotation ?? [0, 0, 0, 1]);
  result.scale.fromArray(node.scale ?? [1, 1, 1]);
  return result;
};

/** 🌳️ Local matrices of every named node after a hierarchy case, `Object3D.attach` keeping each node in place. */
export const hierarchy = (fixture: Fixture, row: Json): Record<string, number[]> => {
  const document = fixture.documents.hierarchy!;
  const scene = new THREE.Scene();
  const nodes = (document.nodes as Json[]).map(object);
  (document.nodes as Json[]).forEach((node, index) => (node.children ?? []).forEach((child: number) => nodes[index]!.add(nodes[child]!)));
  for (const root of document.scenes[0].nodes) scene.add(nodes[root]!);
  scene.updateMatrixWorld(true);
  const named = (name: string) => scene.getObjectByName(name)!;
  if (row.operation === "reparent") (row.parent === null ? scene : named(row.parent)).attach(named(row.nodes[0]));
  if (row.operation === "group") {
    const group = new THREE.Object3D();
    group.name = "Group";
    named(row.nodes[0]).parent!.add(group);
    scene.updateMatrixWorld(true);
    for (const name of row.nodes) group.attach(named(name));
  }
  if (row.operation === "ungroup") {
    const group = named(row.nodes[0]);
    for (const child of [...group.children]) group.parent!.attach(child);
    group.removeFromParent();
  }
  const result: Record<string, number[]> = {};
  scene.traverse((node) => {
    if (node === scene) return;
    node.updateMatrix();
    result[node.name] = node.matrix.elements.map((value) => Number(value.toFixed(9)) + 0);
  });
  return result;
};

/** 📐️ Triangle count, area, enclosed volume and bounds of an indexed triangle list. */
export const measure = (positions: ArrayLike<number>, indices: ArrayLike<number>): Json => {
  const at = (index: number) => new THREE.Vector3(positions[index * 3]!, positions[index * 3 + 1]!, positions[index * 3 + 2]!);
  const box = new THREE.Box3();
  let area = 0;
  let volume = 0;
  for (let offset = 0; offset < indices.length; offset += 3) {
    const triangle = new THREE.Triangle(at(indices[offset]!), at(indices[offset + 1]!), at(indices[offset + 2]!));
    area += triangle.getArea();
    volume += triangle.a.dot(triangle.b.clone().cross(triangle.c)) / 6;
    box.expandByPoint(triangle.a).expandByPoint(triangle.b).expandByPoint(triangle.c);
  }
  const round = (value: number) => Number(value.toFixed(5)) + 0;
  return { triangles: indices.length / 3, area: round(area), volume: round(volume), min: box.min.toArray().map(round), max: box.max.toArray().map(round) };
};

/** 🔷️ The measures of the three.js geometry of a shape case, turned into glTF's +Y up. */
export const shape = (row: Json): Json => {
  const geometry: THREE.BufferGeometry = {
    box: () => new THREE.BoxGeometry(...(row.size as [number, number, number])),
    plane: () => new THREE.PlaneGeometry(row.width, row.depth).rotateX(-Math.PI / 2),
    sphere: () => new THREE.SphereGeometry(row.radius, row.segments, row.rings),
    cylinder: () => new THREE.CylinderGeometry(row.radius, row.radius, row.height, row.segments).rotateY(Math.PI / 2),
    cone: () => new THREE.ConeGeometry(row.radius, row.height, row.segments).rotateY(Math.PI / 2),
    torus: () => new THREE.TorusGeometry(row.radius, row.tube, row.sides, row.segments).rotateX(-Math.PI / 2),
  }[row.shape as "box"]();
  return measure(geometry.getAttribute("position").array, geometry.index!.array);
};
