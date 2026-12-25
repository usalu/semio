/** 🌳️ A tree of axis boxes over the elements of one merged chunk, renderer free: the ones a ray passes through and the ones too small to see are found without visiting every element. A box is six numbers, low then high; a box whose high lies under its low is no element. */

/** 🔭️ Pixels per world unit of the box at `at` in `boxes`, at its nearest and at its farthest point. */
export type WorldPixelScale = (boxes: readonly number[], at: number) => readonly [number, number];

export type WorldBoxTreeNode = {
  readonly bounds: readonly number[];
  readonly largest: number;
  readonly smallest: number;
  readonly items: readonly number[];
  readonly children: readonly WorldBoxTreeNode[];
};

const LEAF_ITEMS = 8;

const longestEdge = (boxes: readonly number[], at: number): number => Math.max(boxes[at + 3]! - boxes[at]!, boxes[at + 4]! - boxes[at + 1]!, boxes[at + 5]! - boxes[at + 2]!);

/** 🌱️ The tree over `items`, each an index of a box in `boxes`; `null` when none of them is a box. */
export function buildWorldBoxTree(boxes: readonly number[], items: readonly number[]): WorldBoxTreeNode | null {
  const held = items.filter((item) => boxes[item * 6 + 3]! >= boxes[item * 6]!);
  return held.length === 0 ? null : grow(boxes, held);
}

function grow(boxes: readonly number[], items: number[]): WorldBoxTreeNode {
  const bounds = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  const centres = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  let largest = 0, smallest = Infinity;
  for (const item of items) {
    const at = item * 6;
    for (let axis = 0; axis < 3; axis += 1) {
      const low = boxes[at + axis]!, high = boxes[at + axis + 3]!;
      bounds[axis] = Math.min(bounds[axis]!, low);
      bounds[axis + 3] = Math.max(bounds[axis + 3]!, high);
      centres[axis] = Math.min(centres[axis]!, (low + high) / 2);
      centres[axis + 3] = Math.max(centres[axis + 3]!, (low + high) / 2);
    }
    const edge = longestEdge(boxes, at);
    largest = Math.max(largest, edge);
    smallest = Math.min(smallest, edge);
  }
  if (items.length <= LEAF_ITEMS) return { bounds, largest, smallest, items, children: [] };
  const axis = [0, 1, 2].reduce((widest, next) => (centres[next + 3]! - centres[next]! > centres[widest + 3]! - centres[widest]! ? next : widest), 0);
  items.sort((a, b) => boxes[a * 6 + axis]! + boxes[a * 6 + axis + 3]! - boxes[b * 6 + axis]! - boxes[b * 6 + axis + 3]!);
  const half = items.length >> 1;
  return { bounds, largest, smallest, items: [], children: [grow(boxes, items.slice(0, half)), grow(boxes, items.slice(half))] };
}

function everyItem(node: WorldBoxTreeNode, visit: (item: number) => void): void {
  for (const item of node.items) visit(item);
  for (const child of node.children) everyItem(child, visit);
}

/** 🔬️ Visits every item whose longest edge covers fewer than `minimum` pixels even at its nearest point. */
export function queryWorldBoxTreeSmall(node: WorldBoxTreeNode | null, boxes: readonly number[], scale: WorldPixelScale, minimum: number, visit: (item: number) => void): void {
  if (!node) return;
  const [near, far] = scale(node.bounds, 0);
  if (node.largest * near < minimum) return everyItem(node, visit);
  if (node.smallest * far >= minimum) return;
  for (const item of node.items) if (longestEdge(boxes, item * 6) * scale(boxes, item * 6)[0] < minimum) visit(item);
  for (const child of node.children) queryWorldBoxTreeSmall(child, boxes, scale, minimum, visit);
}

function crosses(boxes: readonly number[], at: number, origin: readonly number[], direction: readonly number[]): boolean {
  let enter = 0, leave = Infinity;
  for (let axis = 0; axis < 3; axis += 1) {
    const low = boxes[at + axis]! - origin[axis]!, high = boxes[at + axis + 3]! - origin[axis]!;
    if (direction[axis] === 0) {
      if (low > 0 || high < 0) return false;
      continue;
    }
    const first = low / direction[axis]!, second = high / direction[axis]!;
    enter = Math.max(enter, Math.min(first, second));
    leave = Math.min(leave, Math.max(first, second));
  }
  return enter <= leave;
}

/** 🔦️ Visits every item whose box the ray from `origin` along `direction` passes through. */
export function queryWorldBoxTreeRay(node: WorldBoxTreeNode | null, boxes: readonly number[], origin: readonly number[], direction: readonly number[], visit: (item: number) => void): void {
  if (!node || !crosses(node.bounds, 0, origin, direction)) return;
  for (const item of node.items) if (crosses(boxes, item * 6, origin, direction)) visit(item);
  for (const child of node.children) queryWorldBoxTreeRay(child, boxes, origin, direction, visit);
}
