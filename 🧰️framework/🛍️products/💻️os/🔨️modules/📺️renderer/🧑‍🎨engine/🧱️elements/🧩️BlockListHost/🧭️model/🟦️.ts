/** 🧭️ The block list's pure rules: selection, keyboard intents, moving, drop targets, auto-scroll and row windows. Child module of {@link ../🟦️.tsx | BlockListHost}. */
import { editorMenuKey } from "../../⌨️editor-input/menu.ts";
import type { BlockListStep } from "@semio-tech/framework";

//#region 🔖️Selection
export type BlockListPickV1 = { readonly selected: readonly string[]; readonly anchor: string | undefined; readonly merge: "replace" | "invertive"; readonly targets: readonly string[] };

/** ☑️ Applies one click or key pick over the document order: Shift ranges from the anchor, Cmd or Ctrl toggles, else the pick replaces. */
export function blockListPickV1(selected: readonly string[], anchor: string | undefined, order: readonly string[], id: string, modifiers: { readonly shift?: boolean; readonly toggle?: boolean }): BlockListPickV1 {
  const from = anchor === undefined ? -1 : order.indexOf(anchor);
  const to = order.indexOf(id);
  if (modifiers.shift && from >= 0 && to >= 0) {
    const range = order.slice(Math.min(from, to), Math.max(from, to) + 1);
    return { selected: range, anchor, merge: "replace", targets: range };
  }
  if (modifiers.toggle) return { selected: selected.includes(id) ? selected.filter((entry) => entry !== id) : [...selected, id], anchor: id, merge: "invertive", targets: [id] };
  return { selected: [id], anchor: id, merge: "replace", targets: [id] };
}
//#endregion 🔖️Selection

//#region 🔖️Keyboard
export type BlockListIntentV1 = "rename" | "focusNext" | "focusPrevious" | "focusFirst" | "focusLast" | "extendNext" | "extendPrevious" | "toggle" | "selectAll" | "moveUp" | "moveDown" | "movePreviousStep" | "moveNextStep" | "remove" | "duplicate" | "copy" | "cut" | "paste" | "clear" | "menu";
type Modifiers = { readonly isComposing?: boolean; readonly defaultPrevented?: boolean; readonly repeat?: boolean; readonly key: string; readonly altKey?: boolean; readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean };
const PLAIN_KEYS: Readonly<Record<string, BlockListIntentV1>> = { Enter: "rename", F2: "rename", ArrowDown: "focusNext", ArrowUp: "focusPrevious", Home: "focusFirst", End: "focusLast", " ": "toggle", Delete: "remove", Backspace: "remove", Escape: "clear" };
const SHIFT_KEYS: Readonly<Record<string, BlockListIntentV1>> = { ArrowDown: "extendNext", ArrowUp: "extendPrevious" };
const ALT_KEYS: Readonly<Record<string, BlockListIntentV1>> = { ArrowUp: "moveUp", ArrowDown: "moveDown", PageUp: "movePreviousStep", PageDown: "moveNextStep" };
const COMMAND_KEYS: Readonly<Record<string, BlockListIntentV1>> = { a: "selectAll", d: "duplicate", c: "copy", x: "cut", v: "paste" };

/** ⌨️ Names what a key press on a focused row asks for. */
export function blockListKeyIntentV1(press: Modifiers): BlockListIntentV1 | undefined {
  if (editorMenuKey(press)) return "menu";
  const { key, altKey, shiftKey, ctrlKey, metaKey, defaultPrevented, isComposing, repeat } = press;
  if (defaultPrevented || isComposing || (repeat && key !== "ArrowUp" && key !== "ArrowDown" && key !== "PageUp" && key !== "PageDown")) return undefined;
  if (ctrlKey || metaKey) return altKey || shiftKey ? undefined : COMMAND_KEYS[key.toLowerCase()];
  if (altKey) return ALT_KEYS[key];
  return shiftKey ? SHIFT_KEYS[key] : PLAIN_KEYS[key];
}
//#endregion 🔖️Keyboard

//#region 🔖️Moving
export type BlockListPlaceV1 = { readonly toStepId: string; readonly index: number };
export type BlockListEventV1 = { readonly action: string; readonly args: Readonly<Record<string, unknown>> };

/** 🏷️ The selection key of a step row. */
export function blockListStepKeyV1(stepId: string): string {
  return `step:${stepId}`;
}

/** 🔑️ Whether a selection entry names a step: its step key, or its bare id where no block shares it. */
export function blockListNamesStepV1(entry: string, steps: readonly { readonly id: string; readonly blocks: readonly { readonly id: string }[] }[]): boolean {
  return steps.some((step) => entry === blockListStepKeyV1(step.id) || (entry === step.id && !steps.some((other) => other.blocks.some((block) => block.id === entry))));
}

/** 🎯️ Whether the selection holds this step: rows are addressed by kind and id, so a block with the step's id does not select it. */
export function blockListStepSelectedV1(selected: ReadonlySet<string>, stepId: string, steps: readonly { readonly id: string; readonly blocks: readonly { readonly id: string }[] }[]): boolean {
  return selected.has(blockListStepKeyV1(stepId)) || (selected.has(stepId) && blockListNamesStepV1(stepId, steps));
}

/** 🗂️ Every block id in document order. */
export function blockListOrderV1(steps: readonly BlockListStep[]): readonly string[] {
  return steps.flatMap((step) => step.blocks.map((block) => block.id));
}

/** 🔢️ All blocks of a step, delivered or not. */
export const blockListCountV1 = (step: BlockListStep): number => step.blockCount ?? step.blocks.length;

/** 📍️ The positions, within the whole step, of the named blocks a step delivers. */
export function blockListPositionsV1(step: BlockListStep, ids: ReadonlySet<string>): readonly number[] {
  const offset = step.blockOffset ?? 0;
  return step.blocks.flatMap((block, index) => (ids.has(block.id) ? [offset + index] : []));
}

/** 🚚️ Where the moved blocks land for one keyboard step, counted in the destination without them; `undefined` when nothing would change. */
export function blockListMoveTargetV1(steps: readonly BlockListStep[], ids: readonly string[], direction: "up" | "down" | "previousStep" | "nextStep"): BlockListPlaceV1 | undefined {
  const moved = new Set(ids);
  const positions = steps.map((step) => blockListPositionsV1(step, moved));
  const holders = positions.flatMap((found, index) => (found.length > 0 ? [index] : []));
  if (holders.length === 0) return undefined;
  const rest = (index: number): number => blockListCountV1(steps[index]!) - positions[index]!.length;
  const first = holders[0]!;
  const last = holders[holders.length - 1]!;
  const at = (index: number, position: number): BlockListPlaceV1 | undefined => (steps[index] ? { toStepId: steps[index]!.id, index: position } : undefined);
  const end = (index: number): BlockListPlaceV1 | undefined => (steps[index] ? at(index, rest(index)) : undefined);
  if (direction === "previousStep") return end(first - 1);
  if (direction === "nextStep") return at(last + 1, 0);
  if (direction === "up") return positions[first]![0]! > 0 ? at(first, positions[first]![0]! - 1) : end(first - 1);
  const position = positions[last]![positions[last]!.length - 1]! - (positions[last]!.length - 1);
  return position < rest(last) ? at(last, position + 1) : at(last + 1, 0);
}

/** 📨️ The host events that put the blocks, in the given order, at one place: one batch event when the plugin maps it, else one `moveBlock` per block. */
export function blockListMoveEventsV1(steps: readonly BlockListStep[], ids: readonly string[], place: BlockListPlaceV1, batch: boolean): readonly BlockListEventV1[] {
  const to = steps.find((step) => step.id === place.toStepId);
  if (!to || ids.length === 0) return [];
  const moved = new Set(ids);
  const settled = blockListPositionsV1(to, moved);
  if (settled.length === ids.length && settled.every((position, offset) => position === place.index + offset && to.blocks[position - (to.blockOffset ?? 0)]!.id === ids[offset])) return [];
  if (ids.length === 1) {
    const from = steps.find((step) => step.blocks.some((block) => block.id === ids[0]));
    return from ? [{ action: "moveBlock", args: { blockId: ids[0], fromStepId: from.id, toStepId: to.id, index: place.index } }] : [];
  }
  if (batch) return [{ action: "moveBlocks", args: { blockIds: [...ids], toStepId: to.id, index: place.index } }];
  const layout = steps.map((step) => ({ id: step.id, blocks: step.blocks.map((block) => block.id) }));
  const destination = layout.find((step) => step.id === to.id)!;
  const rest = destination.blocks.filter((id) => !moved.has(id));
  const anchor = rest[place.index];
  const events: BlockListEventV1[] = [];
  let previous: string | undefined;
  for (const id of ids) {
    const source = layout.find((step) => step.blocks.includes(id));
    if (!source) continue;
    const from = source.blocks.indexOf(id);
    source.blocks.splice(from, 1);
    const index = previous !== undefined ? destination.blocks.indexOf(previous) + 1 : anchor !== undefined ? destination.blocks.indexOf(anchor) : destination.blocks.length;
    destination.blocks.splice(index, 0, id);
    previous = id;
    if (source !== destination || from !== index) events.push({ action: "moveBlock", args: { blockId: id, fromStepId: source.id, toStepId: destination.id, index } });
  }
  return events;
}
//#endregion 🔖️Moving

//#region 🔖️Dragging
export type BlockListDropItemV1 = { readonly kind: "step" | "block" | "empty"; readonly stepId: string; readonly index: number; readonly top: number; readonly bottom: number };
export type BlockListDropV1 = { readonly stepId: string; readonly index: number; readonly line: number };

/** 🎯️ The insertion place under the pointer and the height of its insertion line, over the rows currently on screen. */
export function blockListDropTargetV1(steps: readonly BlockListStep[], items: readonly BlockListDropItemV1[], ids: readonly string[], y: number): BlockListDropV1 | undefined {
  const item = items.find((candidate) => y < candidate.bottom) ?? items[items.length - 1];
  const step = item && steps.find((candidate) => candidate.id === item.stepId);
  if (!item || !step) return undefined;
  const after = item.kind === "block" && y >= (item.top + item.bottom) / 2;
  const position = item.kind === "block" ? item.index + (after ? 1 : 0) : 0;
  const index = position - blockListPositionsV1(step, new Set(ids)).filter((moved) => moved < position).length;
  const line = item.kind === "step" ? item.bottom : item.kind === "empty" ? (y < item.bottom ? item.top : item.bottom) : after ? item.bottom : item.top;
  return { stepId: step.id, index, line };
}

export const BLOCK_LIST_SCROLL_EDGE = 48;
const SCROLL_SPEED = 24;

/** 📜️ Pixels to scroll in one frame while a drag sits near an edge; faster the closer it is. */
export function blockListAutoScrollV1(y: number, top: number, bottom: number): number {
  const edge = Math.min(BLOCK_LIST_SCROLL_EDGE, (bottom - top) / 2);
  if (edge <= 0) return 0;
  const depth = y < top + edge ? y - (top + edge) : y > bottom - edge ? y - (bottom - edge) : 0;
  return Math.sign(depth) * Math.ceil(Math.min(1, Math.abs(depth) / edge) * SCROLL_SPEED);
}
//#endregion 🔖️Dragging

//#region 🔖️Windowing
export type BlockListSpaceV1 = { readonly total: number; readonly size: number; readonly top: (index: number) => number; readonly at: (y: number) => number };

/** 📏️ The pixel space of `total` rows where only the named rows, in ascending order, differ from `extent`; its cost follows the named rows, never the total. */
export function blockListSpaceV1(total: number, extent: number, known: readonly { readonly at: number; readonly height: number }[]): BlockListSpaceV1 {
  const extra = [0];
  for (const row of known) extra.push(extra[extra.length - 1]! + row.height - extent);
  const lowest = (from: number, to: number, matches: (index: number) => boolean): number => {
    let low = from;
    let high = to;
    while (low < high) {
      const middle = Math.floor((low + high) / 2);
      if (matches(middle)) high = middle;
      else low = middle + 1;
    }
    return low;
  };
  const top = (index: number): number => index * extent + extra[lowest(0, known.length, (row) => known[row]!.at >= index)]!;
  return { total, size: top(total), top, at: (y) => Math.max(0, lowest(0, total, (index) => top(index) > y) - 1) };
}

/** 🪟️ The half-open row range to render for one scroll position. */
export function blockListWindowV1(space: BlockListSpaceV1, scrollTop: number, viewport: number, overscan: number): { readonly start: number; readonly end: number } {
  if (space.total === 0) return { start: 0, end: 0 };
  const top = Math.max(0, Math.min(scrollTop, space.size - viewport));
  return { start: Math.max(0, space.at(top) - overscan), end: Math.min(space.total, space.at(top + viewport - 0.5) + 1 + overscan) };
}
//#endregion 🔖️Windowing
