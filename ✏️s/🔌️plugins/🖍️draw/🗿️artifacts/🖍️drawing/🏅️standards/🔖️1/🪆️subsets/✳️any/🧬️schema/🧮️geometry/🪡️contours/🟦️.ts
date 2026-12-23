/** 🪡️ Contour-level path surgery: scissors, nearest-endpoint joining, compound paths. */
import type { PathGeometrySegment as Segment } from "../../🟦️.ts";
import type { Point } from "../🟦️.ts";

/** 🧵️ One subpath as its start anchor and the edges leaving it in order. */
export interface Contour { start: Point; edges: Exclude<Segment, { kind: "close" }>[]; closed: boolean }

const end = (segment: Segment): Point => (segment as { to: Point }).to;
const tail = (contour: Contour): Point => contour.edges.length ? end(contour.edges.at(-1)!) : contour.start;
const contourSegments = (contour: Contour): Segment[] => [{ kind: "move", to: contour.start }, ...contour.edges, ...(contour.closed ? [{ kind: "close" } as Segment] : [])];

function reversed(contour: Contour): Contour {
  const edges: Contour["edges"] = [];
  for (let index = contour.edges.length - 1; index >= 0; index--) {
    const to = index === 0 ? contour.start : end(contour.edges[index - 1]!), edge = contour.edges[index]!;
    edges.push(edge.kind === "quad" ? { ...edge, to } : edge.kind === "cubic" ? { kind: "cubic", ctrl1: edge.ctrl2, ctrl2: edge.ctrl1, to } : edge.kind === "arc" ? { ...edge, sweep: !edge.sweep, to } : { kind: "line", to });
  }
  return { start: tail(contour), edges, closed: contour.closed };
}

/** ✂️ Splits authored segments into subpaths. */
export function contours(segments: readonly Segment[]): Contour[] {
  const output: Contour[] = [];
  let open = false;
  for (const segment of segments) {
    if (segment.kind === "move") { output.push({ start: segment.to, edges: [], closed: false }); open = true; continue; }
    if (!open) throw new Error("drawing.path.contour-start");
    if (segment.kind === "close") { output.at(-1)!.closed = true; open = false; } else output.at(-1)!.edges.push(segment);
  }
  return output;
}

/** 🔗️ Concatenates subpaths into one segment list. */
export const assemble = (list: readonly Contour[]): Segment[] => list.flatMap(contourSegments);

/** 🚪️ Whether every drawn subpath is closed (`true`), every one is open (`false`) or they mix (`null`). */
export function closedness(segments: readonly Segment[]): boolean | null {
  const drawn = contours(segments).filter(contour => contour.edges.length).map(contour => contour.closed);
  if (!drawn.length) throw new Error("drawing.path.no-edges");
  return drawn.every(closed => closed === drawn[0]) ? drawn[0]! : null;
}

/** ✂️ Cuts at the anchors ending the given segment indices; answers the path keeping the first piece and every further piece. */
export function cut(segments: readonly Segment[], anchors: readonly number[]): { kept: Segment[]; extra: Segment[][] } {
  if (!anchors.length) throw new Error("drawing.path.select-an-anchor-to-cut");
  const wanted = [...new Set(anchors)].sort((a, b) => a - b), kept: Segment[] = [], extra: Segment[][] = [];
  let at = 0, matched = 0;
  for (const contour of contours(segments)) {
    const first = at, count = contour.edges.length;
    at += 1 + count + (contour.closed ? 1 : 0);
    const local = wanted.filter(index => index >= first && index <= first + count).map(index => index - first);
    matched += local.length;
    if (!local.length) { kept.push(...contourSegments(contour)); continue; }
    const edges = [...contour.edges], last = tail(contour);
    if (contour.closed && (last[0] !== contour.start[0] || last[1] !== contour.start[1])) edges.push({ kind: "line", to: contour.start });
    const total = edges.length;
    if (!total) throw new Error("drawing.path.cut-edges");
    const piece = (from: number, length: number): Segment[] => contourSegments({ start: from === 0 ? contour.start : end(edges[from - 1]!), edges: Array.from({ length }, (_, step) => edges[(from + step) % total]!), closed: false });
    let pieces: Segment[][];
    if (contour.closed) {
      const cuts = [...new Set(local.map(anchor => anchor % total))].sort((a, b) => a - b);
      pieces = cuts.map((from, index) => piece(from, (cuts[(index + 1) % cuts.length]! + total - from) % total || total));
    } else {
      if (local.some(anchor => anchor === 0 || anchor >= total)) throw new Error("drawing.path.cut-inner");
      const bounds = [0, ...local, total];
      pieces = bounds.slice(1).map((to, index) => piece(bounds[index]!, to - bounds[index]!));
    }
    kept.push(...pieces[0]!);
    extra.push(...pieces.slice(1));
  }
  if (matched !== wanted.length) throw new Error("drawing.path.missing-path-node");
  return { kept, extra };
}

/** 🤝️ Joins open subpaths into one by repeatedly connecting the two nearest endpoints. */
export function join(paths: readonly (readonly Segment[])[]): Segment[] {
  const chains = paths.flatMap(path => contours(path)).filter(contour => contour.edges.length);
  if (chains.some(contour => contour.closed)) throw new Error("drawing.path.join-needs-open-paths");
  if (chains.length < 2) throw new Error("drawing.path.select-at-least-two-open-paths-to-join");
  if (chains.length > 256) throw new Error("drawing.path.join-many");
  while (chains.length > 1) {
    let best: [number, number, number, boolean, boolean] | null = null;
    for (let first = 0; first < chains.length; first++) for (let second = first + 1; second < chains.length; second++) {
      for (const [fromTail, toHead] of [[true, true], [true, false], [false, true], [false, false]] as const) {
        const a = fromTail ? tail(chains[first]!) : chains[first]!.start, b = toHead ? chains[second]!.start : tail(chains[second]!);
        const distance = Math.hypot(a[0] - b[0], a[1] - b[1]);
        if (!best || distance < best[0]) best = [distance, first, second, fromTail, toHead];
      }
    }
    const [, first, second, fromTail, toHead] = best!;
    let other = chains.splice(second, 1)[0]!;
    if (!toHead) other = reversed(other);
    if (!fromTail) chains[first] = reversed(chains[first]!);
    const chain = chains[first]!, last = tail(chain);
    if (last[0] !== other.start[0] || last[1] !== other.start[1]) chain.edges.push({ kind: "line", to: other.start });
    chain.edges.push(...other.edges);
  }
  return assemble(chains);
}
