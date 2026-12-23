/** 🪢️ The plan of merging any selected set of layers, the TypeScript twin of `🦀️.rs`. */

export type MergeNode = { id: string; hidden?: boolean; locked?: boolean; clipping?: boolean; blend?: string; opacity?: number; mask?: boolean; adjustment?: boolean; children?: MergeNode[] };
export type MergeSet = { parent: string | null; removed: string[]; skipped: string[]; insert: number; blend: string; notes: string[]; hidden: number };

type Entry = { node: MergeNode; path: number[]; shown: boolean; base: number; locked: boolean };

const walk = (layers: MergeNode[], path: number[], shown: boolean, locked: boolean, entries: Entry[]): void => {
  let base: { at: number; shown: boolean } | undefined;
  layers.forEach((node, index) => {
    const at = entries.length;
    const run = node.clipping && base ? base : { at, shown: true };
    const visible = shown && run.shown && !node.hidden;
    if (run.at === at) base = { at, shown: !node.hidden };
    const here = [...path, index];
    const held = locked || Boolean(node.locked);
    entries.push({ node, path: here, shown: visible, base: run.at, locked: held });
    if (node.children) walk(node.children, here, visible, held, entries);
  });
};

const startsWith = (path: number[], prefix: number[]): boolean => prefix.length <= path.length && prefix.every((index, at) => path[at] === index);
const blendOf = (node: MergeNode): string => node.blend ?? "normal";
const neutral = (node: MergeNode): boolean => !node.mask && (node.opacity ?? 1) >= 1 && blendOf(node) === "normal";
const lockedInside = (node: MergeNode): boolean => Boolean(node.locked) || (node.children ?? []).some(lockedInside);

export function mergeSet(layers: MergeNode[], ids: string[]): MergeSet {
  const entries: Entry[] = [];
  walk(layers, [], true, false, entries);
  if (ids.some((id) => !entries.some((entry) => entry.node.id === id))) throw new Error("raster.merge-target-missing");
  const roots: Entry[] = [];
  for (const entry of entries) if (ids.includes(entry.node.id) && !roots.some((root) => startsWith(entry.path, root.path))) roots.push(entry);
  const taken = roots.filter((root) => root.shown);
  if (taken.length === 0 || (taken.length === 1 && !taken[0]!.node.children)) throw new Error("raster.merge-needs-two");
  if (taken.some((root) => root.locked || lockedInside(root.node))) throw new Error("raster-layer-locked");
  const inside = (path: number[]): boolean => taken.some((root) => startsWith(path, root.path));
  const holds = (path: number[]): boolean => taken.some((root) => startsWith(root.path, path));
  if (entries.some((entry, at) => entry.base !== at && entry.shown && inside(entry.path) !== inside(entries[entry.base]!.path))) throw new Error("raster.merge-clipping-split");
  let parent = taken[0]!.path.slice(0, -1);
  for (const root of taken.slice(1)) {
    const other = root.path.slice(0, -1);
    let common = 0;
    while (common < parent.length && parent[common] === other[common]) common++;
    parent = parent.slice(0, common);
  }
  const depth = parent.length;
  const top = taken.at(-1)!.path;
  const position = top[depth]! + (top.length > depth + 1 ? 1 : 0);
  const below = taken.filter((root) => root.path.length === depth + 1 && root.path[depth]! < position).length;
  const within = (entry: Entry): boolean => entry.path.length > depth && startsWith(entry.path, parent);
  const skipped = entries.filter((entry) => within(entry) && !inside(entry.path) && !holds(entry.path) && holds(entry.path.slice(0, -1))).map((entry) => entry.node.id);
  const others = entries.map((entry, at) => ({ entry, at })).filter(({ entry }) => entry.shown && !entry.node.children && !inside(entry.path));
  const first = entries.indexOf(taken[0]!);
  const last = entries.indexOf(taken.at(-1)!);
  const between = others.some(({ at }) => at > first && at < last);
  const under = (limit: number): boolean => others.some(({ at }) => at < limit);
  const wrappers = entries.filter((entry) => within(entry) && !inside(entry.path) && holds(entry.path));
  const shared = blendOf(taken[0]!.node);
  const inherited =
    (shared === "multiply" || shared === "screen") &&
    !between &&
    taken.every((root) => root.path.length === depth + 1 && blendOf(root.node) === shared && !root.node.clipping && !root.node.adjustment);
  const notes = {
    between,
    blend: !inherited && [...taken, ...wrappers].some((entry) => blendOf(entry.node) !== "normal" && under(entries.indexOf(entry))),
    group: wrappers.some((wrapper) => !neutral(wrapper.node) && others.some(({ entry }) => startsWith(entry.path, wrapper.path))),
    adjustment: taken.some((root) => root.node.adjustment && under(first)),
  };
  return {
    parent: depth === 0 ? null : entries.find((entry) => entry.path.length === depth && startsWith(parent, entry.path))!.node.id,
    removed: taken.map((root) => root.node.id),
    skipped,
    insert: position - below,
    blend: inherited ? shared : "normal",
    notes: Object.entries(notes).filter(([, raised]) => raised).map(([name]) => name),
    hidden: roots.length - taken.length,
  };
}
