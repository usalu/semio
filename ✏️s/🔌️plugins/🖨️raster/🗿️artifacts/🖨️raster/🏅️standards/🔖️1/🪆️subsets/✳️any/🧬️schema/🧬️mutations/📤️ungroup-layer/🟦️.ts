/** 📤️ The `ungroup-layer` contract and its pure replay: the group's children take its place, and no layer is ever removed. */

export type UngroupLayer = { layerId: string };

export type UngroupTransform = { x: number; y: number; a: number; b: number; c: number; d: number };

export type UngroupNode = {
  id: string;
  kind: string;
  transform?: UngroupTransform;
  mask?: ({ linked: boolean; transform: UngroupTransform } & Record<string, unknown>) | null;
  children?: UngroupNode[];
} & Record<string, unknown>;

export function parseUngroupLayer(value: unknown): UngroupLayer {
  const row = value as Record<string, unknown> | null;
  if (!row || typeof row !== "object" || typeof row.layerId !== "string" || !row.layerId || Object.keys(row).some(key => key !== "layerId" && key !== "mutation")) throw new TypeError("Invalid ungroup mutation");
  return { layerId: row.layerId };
}

/** 📐️ The affine `group ∘ local`. */
export function releasedTransform(group: UngroupTransform, local: UngroupTransform): UngroupTransform {
  return {
    x: group.a * local.x + group.c * local.y + group.x,
    y: group.b * local.x + group.d * local.y + group.y,
    a: group.a * local.a + group.c * local.b,
    b: group.b * local.a + group.d * local.b,
    c: group.a * local.c + group.c * local.d,
    d: group.b * local.c + group.d * local.d,
  };
}

function place(group: UngroupTransform, child: UngroupNode): UngroupNode {
  if (!child.transform) return child;
  const mask = child.mask && !child.mask.linked ? { ...child.mask, transform: releasedTransform(group, child.mask.transform) } : child.mask;
  return { ...child, transform: releasedTransform(group, child.transform), mask };
}

/** 🐘️ The most layers one ungroup releases, matching the leaf schema's `x-semio-inverse-rows` bound. */
export const UNGROUP_MAXIMUM_CHILDREN = 1365;

/** 🫧️ Replays the mutation on whatever the group holds now; `undefined` is the refusal for a group that no longer exists or is too large. */
export function ungroupLayer(layers: readonly UngroupNode[], { layerId }: UngroupLayer): UngroupNode[] | undefined {
  const at = layers.findIndex(layer => layer.id === layerId);
  const found = layers[at];
  if (found) return found.kind === "group" && found.children!.length <= UNGROUP_MAXIMUM_CHILDREN ? layers.toSpliced(at, 1, ...found.children!.map(child => place(found.transform!, child))) : undefined;
  for (const [index, layer] of layers.entries()) {
    const children = layer.children && ungroupLayer(layer.children, { layerId });
    if (children) return layers.toSpliced(index, 1, { ...layer, children });
  }
  return undefined;
}
