/** 🧭️ Places the finished layers of a region command in a document; twin of the Rust module, over a small layer model whose transform is a translation in `x`. */

export type PlaceLayer = { id: string; kind: "path" | "group" | "boolean"; x: number; fill?: string; stroke?: number; operands?: string[]; children?: PlaceLayer[] };
export type Draft = { readonly id: string; readonly owner: number | null; readonly anchor: number | null };
export type Planned = { readonly sources: readonly string[]; readonly deleted: readonly string[]; readonly creates: readonly Draft[]; readonly selected?: readonly number[]; readonly ordered?: boolean; readonly groups?: readonly number[]; readonly color?: string };
export type Placed = { readonly id: string; readonly parent: string | null; readonly index: number; readonly x: number };

type Index = { layers: Map<string, { parent: string | null; layer: PlaceLayer }>; lists: Map<string | null, string[]> };

function indexOf(layers: readonly PlaceLayer[]): Index {
  const index: Index = { layers: new Map(), lists: new Map() };
  const walk = (parent: string | null, list: readonly PlaceLayer[]): void => {
    for (const layer of list) {
      index.lists.set(parent, [...(index.lists.get(parent) ?? []), layer.id]);
      index.layers.set(layer.id, { parent, layer });
      walk(layer.id, layer.children ?? []);
    }
  };
  walk(null, layers);
  return index;
}

const world = (index: Index, parent: string | null): number => {
  const entry = parent === null ? undefined : index.layers.get(parent);
  return entry ? world(index, entry.parent) + entry.layer.x : 0;
};

/** 📍️ Deletes, then creates each layer under its anchor's parent with its owner's effective transform; answers the created layers and the ids to select. */
export function place(layers: readonly PlaceLayer[], planned: Planned): { created: Placed[]; selection: string[] } {
  const index = indexOf(layers);
  type Slot = string | number;
  const lists = new Map<string | null, Slot[]>(), last = new Map<number | null, Slot>();
  planned.creates.forEach((draft, at) => {
    const anchor = draft.anchor === null ? undefined : planned.sources[draft.anchor];
    const parent = (anchor === undefined ? undefined : index.layers.get(anchor)?.parent) ?? null;
    const list = lists.get(parent) ?? [...(index.lists.get(parent) ?? [])];
    lists.set(parent, list);
    const previous = last.get(draft.anchor) ?? anchor;
    const found = previous === undefined ? -1 : list.indexOf(previous);
    list.splice(found < 0 ? list.length : found + 1, 0, at);
    last.set(draft.anchor, at);
  });
  const gone = new Set(planned.deleted);
  const created: Placed[] = [];
  const selection = (planned.selected ?? []).map((at) => planned.sources[at]!);
  for (const [parent, list] of lists) {
    list.filter((slot) => typeof slot === "number" || !gone.has(slot)).forEach((slot, position) => {
      if (typeof slot !== "number") return;
      const draft = planned.creates[slot]!;
      let id = draft.id;
      for (let ordinal = 2; index.layers.has(id) && !gone.has(id); ordinal += 1) id = `${draft.id}-${ordinal}`;
      const owner = draft.owner === null ? undefined : index.layers.get(planned.sources[draft.owner]!);
      const x = !owner ? 0 : owner.parent === parent ? owner.layer.x : world(index, owner.parent) + owner.layer.x - world(index, parent);
      selection.push(id);
      created.push({ id, parent, index: position, x });
    });
  }
  return { created, selection };
}

/** 🎨️ The first place with the same paint key, per source; a source without key stands alone. */
export const groups = (keys: readonly (string | undefined)[]): number[] => keys.map((key, at) => (key === undefined ? at : keys.indexOf(key)));

/** 🔎️ The notice code of what changed among the sources although none of them did, else `null`. */
export function check(layers: readonly PlaceLayer[], planned: Planned): string | null {
  const index = indexOf(layers), wanted = new Set(planned.sources), gone = new Set(planned.deleted);
  const order: string[] = [], stack = [...(index.lists.get(null) ?? [])].reverse();
  while (stack.length) {
    const id = stack.pop()!;
    if (wanted.has(id)) order.push(id);
    if (index.layers.get(id)!.layer.operands?.some((operand) => gone.has(operand))) return "drawing.publication.source-in-boolean";
    stack.push(...[...(index.lists.get(id) ?? [])].reverse());
  }
  if (planned.ordered && order.join("\n") !== planned.sources.join("\n")) return "drawing.publication.source-order";
  const found = planned.sources.flatMap((id) => index.layers.get(id)?.layer ?? []);
  if (planned.groups?.length && groups(found.map((layer) => layer.fill)).join() !== planned.groups.join()) return "drawing.publication.fills-differ";
  if (planned.color !== undefined && found.some((layer) => layer.fill !== planned.color || (layer.stroke ?? 0) > 0)) return "drawing.publication.source-changed";
  return null;
}
