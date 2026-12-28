/** 📚️ Named swatch groups and global colours: pure operations and the paints they change; twin of the Rust module. */

export const SWATCH_GROUP_CAPACITY = 64;
export const SWATCH_CAPACITY = 1024;
export const SWATCH_ID_LIMIT = 64;
export const SWATCH_NAME_BYTES = 256;
export const PAINT_LINK_CAPACITY = 65_536;

export type SwatchColor = readonly [number, number, number, number];

/** 🎨️ A named colour; its id is unique over all groups. Only a global one can be linked by a paint. */
export interface Swatch {
  readonly id: string;
  readonly name: string;
  readonly color: SwatchColor;
  readonly global: boolean;
}

export interface SwatchGroup {
  readonly id: string;
  readonly name: string;
  readonly swatches: readonly Swatch[];
}

/** ⚙️ One edit of the groups. `moveSwatch.index` counts in the target group without the moved swatch; `addColours` names each new swatch by its hex and skips colours the group already has. */
export type SwatchOperation =
  | { readonly kind: "addGroup"; readonly id: string; readonly name: string }
  | { readonly kind: "renameGroup"; readonly id: string; readonly name: string }
  | { readonly kind: "removeGroup"; readonly id: string }
  | { readonly kind: "addSwatch"; readonly group: string; readonly swatch: Swatch }
  | { readonly kind: "renameSwatch"; readonly id: string; readonly name: string }
  | { readonly kind: "recolourSwatch"; readonly id: string; readonly color: SwatchColor }
  | { readonly kind: "setSwatchGlobal"; readonly id: string; readonly global: boolean }
  | { readonly kind: "removeSwatch"; readonly id: string }
  | { readonly kind: "moveSwatch"; readonly id: string; readonly group: string; readonly index: number }
  | { readonly kind: "addColours"; readonly group: string; readonly colours: readonly (readonly [string, SwatchColor])[] };

/** ⛔️ Why an edit is refused; the groups stay as they were. */
export type SwatchRefusal = "unknownGroup" | "unknownSwatch" | "duplicateId" | "id" | "name" | "colour" | "groupsFull" | "swatchesFull" | "position" | "tooManyLinks";

/** 🖌️ Where a layer paints: a number is a gradient stop. */
export type PaintSlot = "fill" | "stroke" | number;

/** 🔗️ A layer paint: the colour it shows and the global swatch it follows. */
export interface LinkedPaint {
  readonly layer: string;
  readonly slot: PaintSlot;
  readonly color: SwatchColor;
  readonly swatch: string | null;
}

class Refused {
  readonly refusal: SwatchRefusal;
  constructor(refusal: SwatchRefusal) {
    this.refusal = refusal;
  }
}

type Draft = { id: string; name: string; swatches: Swatch[] };

function refuse(refusal: SwatchRefusal): never {
  throw new Refused(refusal);
}

function identifier(id: string): string {
  return id !== "" && [...id].length <= SWATCH_ID_LIMIT && !/[\p{White_Space}\p{Cc}]/u.test(id) ? id : refuse("id");
}

function label(input: string): string {
  const name = input.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "");
  return name !== "" && new TextEncoder().encode(name).length <= SWATCH_NAME_BYTES && !/\p{Cc}/u.test(name) ? name : refuse("name");
}

function colour(color: SwatchColor): SwatchColor {
  return color.length === 4 && color.every(channel => channel >= 0 && channel <= 1) ? color : refuse("colour");
}

const bytes = (color: SwatchColor): number[] => color.map(channel => Math.round(channel * 255));
const hexName = (color: SwatchColor): string => `#${bytes(color).slice(0, color[3] * 255 >= 254.5 ? 3 : 4).map(byte => byte.toString(16).padStart(2, "0")).join("")}`;
const swatches = (groups: readonly SwatchGroup[]): Swatch[] => groups.flatMap(group => [...group.swatches]);

function findGroup(groups: Draft[], id: string): Draft {
  return groups.find(group => group.id === id) ?? refuse("unknownGroup");
}

function findSwatch(groups: Draft[], id: string): [Draft, number] {
  for (const group of groups) {
    const index = group.swatches.findIndex(swatch => swatch.id === id);
    if (index >= 0) return [group, index];
  }
  return refuse("unknownSwatch");
}

function admit(groups: Draft[], input: string): string {
  const id = identifier(input);
  const all = swatches(groups);
  if (all.some(swatch => swatch.id === id)) refuse("duplicateId");
  return all.length >= SWATCH_CAPACITY ? refuse("swatchesFull") : id;
}

function edit(groups: Draft[], operation: SwatchOperation): void {
  switch (operation.kind) {
    case "addGroup": {
      const id = identifier(operation.id);
      const name = label(operation.name);
      if (groups.some(group => group.id === id)) refuse("duplicateId");
      if (groups.length >= SWATCH_GROUP_CAPACITY) refuse("groupsFull");
      groups.push({ id, name, swatches: [] });
      return;
    }
    case "renameGroup": {
      const group = findGroup(groups, operation.id);
      group.name = label(operation.name);
      return;
    }
    case "removeGroup":
      groups.splice(groups.indexOf(findGroup(groups, operation.id)), 1);
      return;
    case "addSwatch": {
      const group = findGroup(groups, operation.group);
      group.swatches.push({ id: admit(groups, operation.swatch.id), name: label(operation.swatch.name), color: colour(operation.swatch.color), global: operation.swatch.global });
      return;
    }
    case "renameSwatch": {
      const [group, index] = findSwatch(groups, operation.id);
      group.swatches[index] = { ...group.swatches[index]!, name: label(operation.name) };
      return;
    }
    case "recolourSwatch": {
      const [group, index] = findSwatch(groups, operation.id);
      group.swatches[index] = { ...group.swatches[index]!, color: colour(operation.color) };
      return;
    }
    case "setSwatchGlobal": {
      const [group, index] = findSwatch(groups, operation.id);
      group.swatches[index] = { ...group.swatches[index]!, global: operation.global };
      return;
    }
    case "removeSwatch": {
      const [group, index] = findSwatch(groups, operation.id);
      group.swatches.splice(index, 1);
      return;
    }
    case "moveSwatch": {
      const [from, position] = findSwatch(groups, operation.id);
      const to = findGroup(groups, operation.group);
      const [moved] = from.swatches.splice(position, 1);
      if (!(Number.isInteger(operation.index) && operation.index >= 0 && operation.index <= to.swatches.length)) refuse("position");
      to.swatches.splice(operation.index, 0, moved!);
      return;
    }
    case "addColours": {
      const group = findGroup(groups, operation.group);
      if (operation.colours.length > SWATCH_CAPACITY) refuse("swatchesFull");
      for (const [id, input] of operation.colours) {
        const color = colour(input);
        const key = bytes(color).join();
        if (group.swatches.some(swatch => bytes(swatch.color).join() === key)) continue;
        group.swatches.push({ id: admit(groups, id), name: hexName(color), color, global: false });
      }
    }
  }
}

/** ⚙️ The groups after `operation`, or the reason it is refused. */
export function applySwatchOperation(groups: readonly SwatchGroup[], operation: SwatchOperation): { readonly groups: SwatchGroup[] } | { readonly refusal: SwatchRefusal } {
  const next: Draft[] = groups.map(group => ({ ...group, swatches: [...group.swatches] }));
  try {
    edit(next, operation);
  } catch (error) {
    if (error instanceof Refused) return { refusal: error.refusal };
    throw error;
  }
  return { groups: next };
}

/** 🔎️ The swatch a paint reference names. */
export function resolveSwatch(groups: readonly SwatchGroup[], id: string): Swatch | undefined {
  return swatches(groups).find(swatch => swatch.id === id);
}

/** 🤝️ A paint made to agree with the swatches: a linked one takes the current colour of its global swatch; without such a swatch the link goes and the carried colour stays. Every event that carries paint or changes a swatch ends here, so no order of concurrent events fails or leaves a stale link. */
export function settlePaint(groups: readonly SwatchGroup[], paint: LinkedPaint): LinkedPaint {
  if (paint.swatch === null) return paint;
  const swatch = resolveSwatch(groups, paint.swatch);
  return swatch?.global ? { ...paint, color: swatch.color } : { ...paint, swatch: null };
}

/** 🔁️ The paints that change when all are settled against `groups`, in order. */
export function settlePaints(groups: readonly SwatchGroup[], paints: readonly LinkedPaint[]): { readonly updates: LinkedPaint[] } | { readonly refusal: SwatchRefusal } {
  if (paints.length > PAINT_LINK_CAPACITY) return { refusal: "tooManyLinks" };
  const colours = new Map(swatches(groups).filter(swatch => swatch.global).map(swatch => [swatch.id, swatch.color]));
  const updates = paints.flatMap((paint): LinkedPaint[] => {
    if (paint.swatch === null) return [];
    const color = colours.get(paint.swatch);
    if (!color) return [{ ...paint, swatch: null }];
    return color.every((channel, index) => channel === paint.color[index]) ? [] : [{ ...paint, color }];
  });
  return { updates };
}
