/** 🖌️ Variable-width brush strokes, the twin of the Rust module. */
import type { PathSegment } from "@semio-tech/framework/2d";
import { fitRings } from "../〰️fitting/🟦️.ts";

type Point = [number, number];
type Node = [number, number, number];

export const BRUSH_NODE_CAPACITY = 2048;
const CAP_STEPS = 8;
const JOIN_ANGLE = Math.PI / 8;

export interface BrushOptions { size: number; smoothing: number; thinning: number }

/** ✍️ One stroke as `[x, y, radius]` nodes; one sample costs constant work. */
export class BrushStroke {
  readonly nodes: Node[] = [];
  private readonly options: BrushOptions;
  private readonly pixel: number;
  private raw: Point = [0, 0];

  constructor(options: BrushOptions, pixel: number) {
    this.options = options;
    this.pixel = Number.isFinite(pixel) && pixel > 0 ? pixel : 0;
  }

  /** ➕️ Records one sample: pen `pressure` sets the width, without it the pointer speed thins the stroke. */
  push(point: Point, pressure: number | null): void {
    if (!point.every(Number.isFinite)) return;
    const half = this.options.size / 2;
    const step = this.nodes.length === 0 || this.pixel === 0 ? 0 : Math.hypot(point[0] - this.raw[0], point[1] - this.raw[1]) / (this.pixel * 24);
    const target = pressure !== null && Number.isFinite(pressure) ? half * (0.15 + 0.85 * Math.min(1, Math.max(0, pressure))) : half * Math.max(0.15, 1 - this.options.thinning * Math.min(1, step));
    this.raw = point;
    const last = this.nodes[this.nodes.length - 1];
    if (!last) {
      this.nodes.push([point[0], point[1], target]);
      return;
    }
    const [x, y, radius] = last;
    const follow = 1 - 0.8 * Math.min(1, Math.max(0, this.options.smoothing));
    const next: Node = [x + (point[0] - x) * follow, y + (point[1] - y) * follow, radius + (target - radius) * follow];
    const spacing = this.pixel * 2 ** Math.min(30, Math.floor(this.nodes.length / BRUSH_NODE_CAPACITY));
    const moved = Math.hypot(next[0] - x, next[1] - y);
    if (moved > 0 && moved >= spacing) this.nodes.push(next);
  }

  /** 🏁️ Ends the stroke exactly at the release point with the width it had there. */
  end(point: Point): void {
    const last = this.nodes[this.nodes.length - 1];
    if (last && point.every(Number.isFinite) && Math.hypot(point[0] - last[0], point[1] - last[1]) > 0) this.nodes.push([point[0], point[1], last[2]]);
  }

  /** ⭕️ The closed outline: left side, end cap, right side backwards, start cap. Fill it with the nonzero rule. */
  outline(): Point[] {
    const at = (node: Node, angle: number): Point => [node[0] + node[2] * Math.cos(angle), node[1] + node[2] * Math.sin(angle)];
    const arc = (ring: Point[], node: Node, from: number, sweep: number, steps: number) => {
      for (let step = 0; step <= steps; step++) ring.push(at(node, from + sweep * step / steps));
    };
    const nodes = this.nodes, count = nodes.length;
    if (count === 0) return [];
    if (count === 1) {
      const ring: Point[] = [];
      arc(ring, nodes[0]!, 0, 2 * Math.PI * (1 - 1 / (CAP_STEPS * 2)), CAP_STEPS * 2 - 1);
      return ring;
    }
    const heading = (index: number) => Math.atan2(nodes[index + 1]![1] - nodes[index]![1], nodes[index + 1]![0] - nodes[index]![0]);
    const turn = (from: number, to: number) => ((((to - from + Math.PI) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI)) - Math.PI;
    const quarter = Math.PI / 2, left: Point[] = [], right: Point[] = [];
    nodes.forEach((node, index) => {
      const incoming = heading(Math.max(0, index - 1)), outgoing = heading(Math.min(index, count - 2)), bend = turn(incoming, outgoing);
      for (const [side, ring] of [[quarter, left], [-quarter, right]] as const) {
        if (Math.abs(bend) <= JOIN_ANGLE) ring.push(at(node, incoming + bend / 2 + side));
        else if (bend * side < 0) arc(ring, node, incoming + side, bend, Math.ceil(Math.abs(bend) / JOIN_ANGLE));
        else ring.push(at(node, incoming + side), at(node, outgoing + side));
      }
    });
    const ring = left, end = heading(count - 2), start = heading(0);
    for (let step = 1; step < CAP_STEPS; step++) ring.push(at(nodes[count - 1]!, end + quarter - Math.PI * step / CAP_STEPS));
    for (let index = right.length - 1; index >= 0; index--) ring.push(right[index]!);
    for (let step = 1; step < CAP_STEPS; step++) ring.push(at(nodes[0]!, start - quarter - Math.PI * step / CAP_STEPS));
    return ring;
  }

  /** 〰️ The outline fitted within `tolerance` to an ordinary closed path. */
  segments(tolerance: number): PathSegment[] {
    return fitRings([this.outline()], tolerance);
  }
}
