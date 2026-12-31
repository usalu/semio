/** 📦️ Per-node BRep attachments in a posed glTF assembly. */
export const BREP_ASSEMBLY_EXTENSION = "SEMIO_brep_assembly";
export const MAX_BREP_ASSEMBLY_PARTS = 4096;
export interface BrepAssemblyPart {
  readonly node: number;
  readonly sourceBufferView?: number;
  readonly topologyBufferView?: number;
}

/** 🎟️ Validates the bounded structural descriptor; scene ownership and byte ranges are checked by its caller. */
export function brepAssemblyParts(value: unknown): readonly BrepAssemblyPart[] | undefined {
  if (value === undefined) return;
  const invalid = () => { throw new Error("GLB BRep assembly descriptor is invalid"); };
  if (!value || typeof value !== "object" || Array.isArray(value) || Object.keys(value).length !== 1 || !("parts" in value) || !Array.isArray(value.parts) || !value.parts.length || value.parts.length > MAX_BREP_ASSEMBLY_PARTS) return invalid();
  const nodes = new Set<number>(), views = new Set<number>();
  const index = (x: unknown): x is number => typeof x === "number" && Number.isInteger(x) && x >= 0 && x <= 0xffffffff;
  for (const row of value.parts) {
    if (!row || typeof row !== "object" || Array.isArray(row) || Object.keys(row).some(key => !["node", "sourceBufferView", "topologyBufferView"].includes(key)) || !index(row.node) || nodes.has(row.node) || (!Object.hasOwn(row, "sourceBufferView") && !Object.hasOwn(row, "topologyBufferView"))) return invalid();
    nodes.add(row.node);
    for (const key of ["sourceBufferView", "topologyBufferView"] as const) if (Object.hasOwn(row, key)) {
      if (!index(row[key]) || views.has(row[key])) return invalid();
      views.add(row[key]);
    }
  }
  return value.parts as BrepAssemblyPart[];
}

/** 🌳️ Validates unique active-scene ownership and excludes deformation under display anchors. */
export function validateBrepAssemblyOwnership(document: unknown, parts: readonly BrepAssemblyPart[]): void {
  const invalid = () => { throw new Error("GLB BRep assembly scene ownership is invalid"); };
  if (!document || typeof document !== "object" || Array.isArray(document)) return invalid();
  const doc = document as Record<string, any>, nodes = doc.nodes, scenes = doc.scenes;
  if (!Array.isArray(nodes) || nodes.length > MAX_BREP_ASSEMBLY_PARTS || !Array.isArray(scenes) || !Number.isInteger(doc.scene ?? 0)) return invalid();
  const scene = scenes[doc.scene ?? 0];
  if (!scene || !Array.isArray(scene.nodes) || scene.nodes.length > MAX_BREP_ASSEMBLY_PARTS) return invalid();
  if (parts.length > nodes.length) return invalid();
  const anchors = new Map(parts.map(part => [part.node, part]));
  if (anchors.size !== parts.length) return invalid();
  const scheduled = new Set<number>(), found = new Set<number>();
  const stack: { node: number; owner?: BrepAssemblyPart }[] = [];
  const schedule = (children: readonly unknown[], owner?: BrepAssemblyPart) => {
    if (children.length > nodes.length) return invalid();
    for (const node of children) {
      if (typeof node !== "number" || !Number.isInteger(node) || node < 0 || node >= nodes.length || scheduled.has(node)) return invalid();
      scheduled.add(node);
      stack.push({ node, owner });
    }
  };
  schedule(scene.nodes);
  while (stack.length) {
    const { node, owner } = stack.pop()!;
    const entry = nodes[node];
    if (!entry || typeof entry !== "object" || Array.isArray(entry)) return invalid();
    const own = anchors.get(node);
    if (own && owner) return invalid();
    if (own) found.add(node);
    const active = own ?? owner;
    if (active?.topologyBufferView !== undefined) {
      if (entry.skin !== undefined || entry.weights !== undefined || entry.extensions?.EXT_mesh_gpu_instancing !== undefined) return invalid();
      if (entry.mesh !== undefined) {
        if (!Number.isInteger(entry.mesh) || !Array.isArray(doc.meshes) || !doc.meshes[entry.mesh]) return invalid();
        const mesh = doc.meshes[entry.mesh];
        if (mesh.weights !== undefined || !Array.isArray(mesh.primitives) || mesh.primitives.some((primitive: unknown) =>
          !primitive || typeof primitive !== "object" || Array.isArray(primitive) || ("targets" in primitive && primitive.targets !== undefined))) return invalid();
      }
    }
    if (entry.children !== undefined) {
      if (!Array.isArray(entry.children)) return invalid();
      schedule(entry.children, active);
    }
  }
  if (found.size !== anchors.size) invalid();
}
