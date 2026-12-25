/** 🔬️ Reports whether an exported GLB carries a texture and how closed its surface is (vertices welded by position): triangles, open edges, connected parts.
 * Usage (repo root): bun <this file> <mesh.glb> */
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { NodeIO } = createRequire(resolve("package.json"))("@gltf-transform/core");
const document = await new NodeIO().read(process.argv[2]!);
const welded = new Map<string, number>(), parent: number[] = [], edges = new Map<string, number>(), triangles: number[][] = [];
const root = (index: number): number => {
  while (parent[index] !== index) index = parent[index] = parent[parent[index]!]!;
  return index;
};
let textured = false;
for (const mesh of document.getRoot().listMeshes())
  for (const primitive of mesh.listPrimitives()) {
    textured ||= !!primitive.getMaterial()?.getBaseColorTexture()?.getImage()?.length;
    const position = primitive.getAttribute("POSITION"), indices = primitive.getIndices()?.getArray() ?? Array.from({ length: position.getCount() }, (_, i) => i);
    const slot = (index: number): number => {
      const key = position.getElement(index, []).map((value: number) => value.toFixed(5)).join(" ");
      let found = welded.get(key);
      if (found === undefined) {
        found = welded.size;
        welded.set(key, found);
        parent.push(found);
      }
      return found;
    };
    for (let at = 0; at + 2 < indices.length; at += 3) triangles.push([slot(indices[at]!), slot(indices[at + 1]!), slot(indices[at + 2]!)]);
  }
for (const [a, b, c] of triangles) {
  if (a === b || b === c || a === c) continue;
  for (const [u, v] of [[a, b], [b, c], [c, a]]) {
    const key = u! < v! ? `${u} ${v}` : `${v} ${u}`;
    edges.set(key, (edges.get(key) ?? 0) + 1);
    parent[root(u!)] = root(v!);
  }
}
const parts = new Map<number, number>();
for (const [a] of triangles) parts.set(root(a!), (parts.get(root(a!)) ?? 0) + 1);
console.log(JSON.stringify({ textured, vertices: welded.size, triangles: triangles.length, openEdges: [...edges.values()].filter((count) => count === 1).length, edges: edges.size, parts: parts.size, largestPartShare: +(Math.max(...parts.values()) / triangles.length).toFixed(3) }));
