/** 🧲️ TypeScript twin of merge admission: the adjacent sibling range one merge of the selection replaces. */
export type MergeNode = { readonly id: string; readonly locked: boolean; readonly blendsPlainly: boolean; readonly children?: MergeNode[] };
export type MergeRange = { readonly parent?: string; readonly start: number; readonly count: number };

type Root = { readonly node: MergeNode; readonly parent: MergeNode | undefined; readonly index: number; readonly lockedAbove: boolean };

const roots = (layers: readonly MergeNode[], ids: readonly string[], parent?: MergeNode, lockedAbove = false): Root[] =>
  layers.flatMap((node, index) => (ids.includes(node.id) ? [{ node, parent, index, lockedAbove }] : roots(node.children ?? [], ids, node, lockedAbove || node.locked)));
const all = (layers: readonly MergeNode[]): MergeNode[] => layers.flatMap((node) => [node, ...all(node.children ?? [])]);

export function mergeRange(layers: readonly MergeNode[], ids: readonly string[]): MergeRange {
  if (ids.some((id) => !all(layers).some((node) => node.id === id))) throw new Error("raster.merge-target-missing");
  const chosen = roots(layers, ids);
  const first = chosen[0];
  if (!first || (chosen.length === 1 && !first.node.children)) throw new Error("raster.merge-needs-two");
  chosen.forEach((root, offset) => {
    if (root.parent !== first.parent || root.index !== first.index + offset) throw new Error("raster.merge-not-adjacent");
    if (!root.node.blendsPlainly) throw new Error("raster.merge-backdrop-dependent");
    if (root.lockedAbove || all([root.node]).some((node) => node.locked)) throw new Error("raster-layer-locked");
  });
  return { ...(first.parent ? { parent: first.parent.id } : {}), start: first.index, count: chosen.length };
}
