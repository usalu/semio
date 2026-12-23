/** 🧹️ What a tidied layout means for comments and frames: a frame keeps its room around its nodes, a comment stays by its nearest node, nothing ends up on top of anything else.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | annotations}; the guest twin is `🧬️schema/🗒️annotations/🧹️tidy/🦀️.rs` of the flow plugin and both follow its `🧫️cases.json`.
 */

import { annotationBox, moveOperation, overlaps, paramOperation, type Annotation, type AnnotationOperation, type Rect } from "../🟦️.ts";

export const TIDY_GAP = 24;

export type TidyNode = { readonly id: string; readonly x: number; readonly y: number; readonly width: number; readonly height: number };
export type TidyMoves = ReadonlyMap<string, { readonly x: number; readonly y: number }>;
export type Tidied = { readonly nodes: ReadonlyMap<string, { readonly x: number; readonly y: number }>; readonly annotations: ReadonlyMap<string, Rect> };

type Point = { x: number; y: number };
type Group = { readonly nodes: number[]; readonly frames: number[]; readonly notes: number[]; readonly id: string };

const inside = (rect: Rect, x: number, y: number): boolean => x >= rect.left && x <= rect.left + rect.width && y >= rect.top && y <= rect.top + rect.height;
const encloses = (outer: Annotation, inner: Annotation): boolean => inner.width * inner.height < outer.width * outer.height && inside(annotationBox(outer), inner.x, inner.y) && inside(annotationBox(outer), inner.x + inner.width, inner.y + inner.height);
const centre = (annotation: Annotation): Point => ({ x: annotation.x + annotation.width / 2, y: annotation.y + annotation.height / 2 });

function union(rects: readonly Rect[]): Rect {
  const left = Math.min(...rects.map((rect) => rect.left)), top = Math.min(...rects.map((rect) => rect.top));
  return { left, top, width: Math.max(...rects.map((rect) => rect.left + rect.width)) - left, height: Math.max(...rects.map((rect) => rect.top + rect.height)) - top };
}

/** 🧭️ Where nodes and annotations end up once the tidy `moves` are applied; `nodes` and `annotations` are as they were before. */
export function tidyAnnotations(nodes: readonly TidyNode[], annotations: readonly Annotation[], moves: TidyMoves): Tidied {
  if (annotations.length === 0 || moves.size === 0) return { nodes: new Map(), annotations: new Map() };
  const at: Point[] = nodes.map((node) => ({ ...(moves.get(node.id) ?? node) }));
  const frames = annotations.filter((annotation) => annotation.kind === "canvasFrame");
  const members = frames.map((frame) => nodes.flatMap((node, index) => (inside(annotationBox(frame), node.x, node.y) ? [index] : [])));
  const nested = frames.map((outer) => frames.flatMap((inner, index) => (encloses(outer, inner) ? [index] : [])));
  const holding = frames.map((_, index) => [...new Set([index, ...nested[index]!].flatMap((frame) => members[frame]!))]);
  const group = frames.map((_, index) => index);
  const root = (index: number): number => (group[index] === index ? index : (group[index] = root(group[index]!)));
  const owner = new Map<number, number>();
  frames.forEach((_, index) => {
    for (const inner of nested[index]!) group[root(inner)] = root(index);
    for (const node of holding[index]!) {
      const first = owner.get(node);
      if (first === undefined) owner.set(node, index);
      else group[root(index)] = root(first);
    }
  });

  const sized = new Map<number, Rect>();
  frames.forEach((frame, index) => {
    const held = holding[index]!;
    if (held.length === 0) return;
    const span = (points: readonly Point[]) => ({ left: Math.min(...points.map((point) => point.x)), top: Math.min(...points.map((point) => point.y)), right: Math.max(...points.map((point) => point.x)), bottom: Math.max(...points.map((point) => point.y)) });
    const before = span(held.map((node) => nodes[node]!)), after = span(held.map((node) => at[node]!));
    const left = frame.x + after.left - before.left, top = frame.y + after.top - before.top;
    sized.set(index, { left, top, width: Math.max(40, frame.x + frame.width + after.right - before.right - left), height: Math.max(40, frame.y + frame.height + after.bottom - before.bottom - top) });
  });

  const notes = [...annotations.filter((annotation) => annotation.kind === "canvasComment"), ...frames.filter((_, index) => !sized.has(index))];
  const anchors = notes.map((note) => {
    const point = centre(note);
    const holder = [...sized.keys()].filter((index) => inside(annotationBox(frames[index]!), point.x, point.y)).sort((a, b) => frames[a]!.width * frames[a]!.height - frames[b]!.width * frames[b]!.height)[0];
    const reachable = holder === undefined ? nodes.map((_, index) => index) : holding[holder]!;
    let anchor: number | undefined;
    let best = Infinity;
    for (const index of reachable) {
      const distance = (nodes[index]!.x - point.x) ** 2 + (nodes[index]!.y - point.y) ** 2;
      if (distance < best) [anchor, best] = [index, distance];
    }
    return { anchor, holder };
  });
  const placed = (note: number): Rect => {
    const { anchor } = anchors[note]!;
    const from = anchor === undefined ? null : nodes[anchor]!;
    const to = anchor === undefined ? null : at[anchor]!;
    return { left: notes[note]!.x + (to && from ? to.x - from.x : 0), top: notes[note]!.y + (to && from ? to.y - from.y : 0), width: notes[note]!.width, height: notes[note]!.height };
  };
  const nodeRect = (index: number): Rect => ({ left: at[index]!.x - nodes[index]!.width / 2, top: at[index]!.y - nodes[index]!.height / 2, width: nodes[index]!.width, height: nodes[index]!.height });

  const groups = new Map<number, Group>();
  for (const index of sized.keys()) {
    const key = root(index);
    if (!groups.has(key)) groups.set(key, { nodes: [], frames: [], notes: [], id: frames[index]!.id });
    groups.get(key)!.frames.push(index);
  }
  nodes.forEach((node, index) => {
    const held = owner.get(index);
    if (held !== undefined) groups.get(root(held))!.nodes.push(index);
    else groups.set(-1 - index, { nodes: [index], frames: [], notes: [], id: node.id });
  });
  anchors.forEach(({ holder }, note) => {
    if (holder !== undefined) groups.get(root(holder))!.notes.push(note);
  });

  const shifted: number[] = notes.map(() => 0);
  const boxOf = (entry: Group): Rect => union([...entry.nodes.map(nodeRect), ...entry.frames.map((index) => sized.get(index)!), ...entry.notes.map(placed)]);
  const settled: { readonly box: Rect; readonly framed: boolean }[] = [];
  const order = [...groups.values()].map((entry) => ({ entry, box: boxOf(entry) })).sort((a, b) => a.box.top - b.box.top || a.box.left - b.box.left || (a.entry.id < b.entry.id ? -1 : 1));
  for (const { entry, box } of order) {
    const framed = entry.frames.length > 0;
    let drop = 0;
    for (;;) {
      const moved = { ...box, top: box.top + drop };
      const blocker = settled.find((other) => (framed || other.framed) && overlaps(other.box, moved));
      if (!blocker) break;
      drop = blocker.box.top + blocker.box.height + TIDY_GAP - box.top;
    }
    for (const node of entry.nodes) at[node]!.y += drop;
    for (const index of entry.frames) sized.set(index, { ...sized.get(index)!, top: sized.get(index)!.top + drop });
    for (const note of entry.notes) if (anchors[note]!.anchor === undefined) shifted[note] = drop;
    settled.push({ box: { ...box, top: box.top + drop }, framed });
  }

  const blockers: Rect[] = [...nodes.map((_, index) => nodeRect(index)), ...settled.filter((other) => other.framed).map((other) => other.box)];
  const result = new Map<string, Rect>();
  for (const [index, rect] of sized) result.set(frames[index]!.id, rect);
  notes.forEach((note, index) => {
    const { holder, anchor } = anchors[index]!;
    let rect = placed(index);
    rect = { ...rect, top: rect.top + shifted[index]! };
    const inner = holder === undefined ? blockers : blockers.slice(0, nodes.length);
    if (anchor !== undefined)
      for (;;) {
        const blocker = inner.find((other) => overlaps(other, rect));
        if (!blocker) break;
        rect = { ...rect, top: blocker.top - rect.height - TIDY_GAP };
      }
    result.set(note.id, rect);
    blockers.push(rect);
  });
  return { nodes: new Map(nodes.map((node, index) => [node.id, at[index]!])), annotations: result };
}

/** ✉️ The rows that carry a tidy's `move` rows over to comments and frames and push apart what would overlap, for the same edit and so the same undo step. */
export function tidyFollowRows(boxes: readonly TidyNode[], annotations: readonly Annotation[], rows: readonly Readonly<Record<string, unknown>>[], gestureId: string): readonly AnnotationOperation[] {
  const moves = new Map<string, Point>();
  const byId = new Map(boxes.map((node) => [node.id, node]));
  for (const row of rows) {
    if (row.operation !== "move") continue;
    for (const id of row.nodeIds as readonly string[]) {
      const node = byId.get(id);
      if (node) moves.set(id, { x: node.x + (row.dx as number), y: node.y + (row.dy as number) });
    }
  }
  const tidied = tidyAnnotations(boxes, annotations, moves);
  const out: AnnotationOperation[] = [];
  const shift = (id: string, dx: number, dy: number) => {
    if (dx !== 0 || dy !== 0) out.push(moveOperation([id], dx, dy, gestureId));
  };
  for (const node of boxes) {
    const to = tidied.nodes.get(node.id);
    const sent = moves.get(node.id) ?? node;
    if (to) shift(node.id, to.x - sent.x, to.y - sent.y);
  }
  for (const annotation of annotations) {
    const to = tidied.annotations.get(annotation.id);
    if (!to) continue;
    shift(annotation.id, to.left - annotation.x, to.top - annotation.y);
    if (to.width !== annotation.width) out.push(paramOperation(annotation.id, "width", Math.round(to.width)));
    if (to.height !== annotation.height) out.push(paramOperation(annotation.id, "height", Math.round(to.height)));
  }
  return out;
}

