/** 🛂️ Whether the current drawing still holds what a region job read from the drawing it started with; twin of the Rust module. */
export type SourceLayer = { id: string; kind: string; x?: number; visible?: boolean; locked?: boolean; d?: number; points?: number; stroke?: number; fill?: boolean; rule?: string; operation?: string; operands?: string[]; children?: SourceLayer[]; length?: number; last?: string };
export type Reads = { stroke: boolean; fill: boolean; rule: boolean };
export type Cursor = { position: number; items: number };
export type Refusal = "changed" | "gone" | "locked";

const indexes = new WeakMap<readonly SourceLayer[], Map<string, SourceLayer[]>>();

/** 🗂️ Every layer of a drawing by id with its chain of ancestors, built once per drawing. */
function indexed(layers: readonly SourceLayer[]): Map<string, SourceLayer[]> {
  let index = indexes.get(layers);
  if (index) return index;
  const built = new Map<string, SourceLayer[]>();
  const walk = (entries: readonly SourceLayer[], chain: SourceLayer[]) => {
    for (const layer of entries) {
      const at = [...chain, layer];
      built.set(layer.id, at);
      if (layer.children) walk(layer.children, at);
    }
  };
  walk(layers, []);
  indexes.set(layers, built);
  return built;
}

const shown = (chain: SourceLayer[]) => `${chain.every(layer => layer.visible !== false)} ${chain.some(layer => layer.locked === true)}`;
const placed = (chain: SourceLayer[]) => chain.reduce((sum, layer) => sum + (layer.x ?? 0), 0);
const segment = (layer: SourceLayer, at: number) => !at ? 0 : at + 1 === (layer.points ?? 2) ? layer.d : at;
const PIECE = 1024;
const text = (layer: SourceLayer) => layer.kind === "text" ? "x".repeat(layer.length! - 1) + layer.last : "";
const PAUSED = Symbol(), DIFFERS = Symbol();

/** ⚖️ Whether one source differs; `null` when the items of this turn are used up. */
export function sourceChanged(base: readonly SourceLayer[], current: readonly SourceLayer[], id: string, reads: Reads, cursor: Cursor): boolean | null {
  for (const drawing of [base, current]) {
    if (!cursor.items) return null;
    if (!indexes.has(drawing)) cursor.items = Math.max(cursor.items - indexed(drawing).size, 0);
  }
  if (!cursor.items) return null;
  const before = indexed(base).get(id), after = indexed(current).get(id);
  if (!before || !after) return true;
  if (shown(before) !== shown(after) || placed(before) !== placed(after)) return true;
  let seen = 0, items = Math.max(cursor.items - 1, 1);
  const from = cursor.position;
  const unit = (same: () => boolean) => {
    const at = seen++;
    if (at < from) return;
    if (!items) { cursor.position = at; throw PAUSED; }
    items--;
    if (!same()) throw DIFFERS;
  };
  const header = (a: SourceLayer, b: SourceLayer, root: boolean) => a.id === b.id && a.kind === b.kind && (root || a.x === b.x && a.visible === b.visible && a.locked === b.locked)
    && (!reads.stroke || (a.stroke || 0) === (b.stroke || 0)) && (!reads.fill || !!a.fill === !!b.fill) && (!reads.rule || a.rule === b.rule)
    && a.operation === b.operation && JSON.stringify(a.operands) === JSON.stringify(b.operands) && a.children?.length === b.children?.length && (a.points ?? 2) === (b.points ?? 2) && a.length === b.length;
  const node = (a: SourceLayer, b: SourceLayer, root: boolean): void => {
    unit(() => header(a, b, root));
    if (a.kind === "path") {
      const skipped = Math.min(Math.max(from - seen, 0), a.points ?? 2);
      seen += skipped;
      for (let at = skipped; at < (a.points ?? 2); at++) unit(() => segment(a, at) === segment(b, at));
    }
    if (a.kind === "text") {
      const left = text(a), right = text(b);
      for (let at = 0; at < left.length; at += PIECE) unit(() => left.slice(at, at + PIECE) === right.slice(at, at + PIECE));
    }
    for (const child of a.children ?? []) {
      const other = b.children?.find(entry => entry.id === child.id);
      if (!other) throw DIFFERS;
      node(child, other, false);
    }
  };
  try {
    node(before.at(-1)!, after.at(-1)!, true);
    return false;
  } catch (stop) {
    if (stop === DIFFERS) return true;
    if (stop === PAUSED) return null;
    throw stop;
  } finally {
    cursor.items = items;
  }
}

/** 🏷️ The notice of a source `sourceChanged` reported. */
export function refusal(base: readonly SourceLayer[], current: readonly SourceLayer[], id: string): Refusal {
  const chain = indexed(current).get(id), before = indexed(base).get(id);
  return !chain ? "gone" : before && shown(before) !== shown(chain) ? "locked" : "changed";
}

/** 🧷️ `ids` and everything their geometry comes from in `base`. */
export function sources(base: readonly SourceLayer[], ids: readonly string[]): string[] {
  const queue = [...ids], seen = new Set<string>(), out: string[] = [];
  for (let at = 0; at < queue.length; at++) {
    const id = queue[at]!;
    if (seen.has(id)) continue;
    seen.add(id);
    const layer = indexed(base).get(id)?.at(-1);
    if (!layer) continue;
    queue.push(...layer.operands ?? [], ...layer.children?.map(child => child.id) ?? []);
    out.push(id);
  }
  return out;
}
