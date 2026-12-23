/** 🪡️ Granted region operations: stroke outline, path offset and Boolean flattening reuse the paint and Boolean kernels. */
import { BooleanJob } from "@semio-tech/framework/2d/booleans";
import { PathBooleanJob, type PathBooleanOperand } from "@semio-tech/framework/2d/booleans/paths";
import type { RetainedWorkLedger } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import { OffsetBuilder, type OffsetPlan } from "./↔️offset/🟦️.ts";
import type { PathGeometrySegment } from "../../../🟦️.ts";
import type { Matrix, Point } from "../../../🧮️geometry/🟦️.ts";
import { BrushStroke } from "../../../🧮️geometry/🖌️brush/🟦️.ts";
import { decoratedOutline, type DecoratedStroke } from "../../🎀️decoration/🟦️.ts";

export type RegionRings = Point[][];
type FillRule = "nonzero" | "evenodd";
type Join = "miter" | "round" | "bevel";
export type RegionOperand = { segments: PathGeometrySegment[]; transform: Matrix; fillRule: FillRule } | { node: number };
export interface RegionNode { operation: "union" | "difference" | "intersection" | "xor"; operands: RegionOperand[] }
export type RegionRequest =
  | { kind: "outline"; segments: PathGeometrySegment[]; transform: Matrix; fillRule: FillRule; stroke: DecoratedStroke; flatness?: number }
  | { kind: "offset"; segments: PathGeometrySegment[]; fillRule: FillRule; closed: boolean; distance: number; join: Join; flatness: number }
  | { kind: "resolve"; nodes: RegionNode[]; flatness: number };

const EPSILON = 1e-8, MAX_WORK = 1e9;

/** 🧽️ The closed area a round eraser of `radius` sweeps along `trail`. */
export function eraserOutline(trail: readonly Point[], radius: number): PathGeometrySegment[] {
  const stroke = new BrushStroke({ size: radius * 2, smoothing: 0, thinning: 0 }, 0);
  for (const point of trail) stroke.push([point[0], point[1]], null);
  return [...stroke.outline().map((to, index) => ({ kind: index ? "line" : "move", to }) as PathGeometrySegment), { kind: "close" }];
}

/** ✂️ What remains of a filled region placed by `transform` after the eraser's `trail`, given in world coordinates. */
export function eraseRequest(segments: PathGeometrySegment[], transform: Matrix, fillRule: FillRule, trail: readonly Point[], radius: number, flatness: number): RegionRequest {
  const operands: RegionOperand[] = [{ segments, transform, fillRule }, { segments: eraserOutline(trail, radius), transform: [1, 0, 0, 1, 0, 0], fillRule: "nonzero" }];
  return { kind: "resolve", nodes: [{ operation: "difference", operands }], flatness };
}
type KernelSegment = { kind: string; to?: readonly number[] };

function ringsOf(segments: readonly KernelSegment[]): RegionRings {
  const rings: RegionRings = [];
  for (const segment of segments) {
    if (segment.kind === "move") rings.push([[segment.to![0]!, segment.to![1]!]]);
    else if (segment.kind === "line") rings.at(-1)?.push([segment.to![0]!, segment.to![1]!]);
  }
  return rings;
}

const boolean = (plan: OffsetPlan): BooleanJob => new BooleanJob({ ...plan, epsilon: EPSILON, maxEdges: 262144, maxParameters: 1048576, maxAtomicEdges: 262144, maxSegments: 327680, maxWork: MAX_WORK });

/** ⏱️ Advances exactly one kernel job per call under the caller's ledger. */
export class RegionJob {
  private offset: OffsetBuilder | null = null;
  private normalize: BooleanJob | null = null;
  private combine: BooleanJob | null = null;
  private resolve: PathBooleanJob[] = [];
  private rings: RegionRings | null = null;
  private current: PathBooleanJob | BooleanJob | null = null;
  private readonly request: RegionRequest;
  constructor(request: RegionRequest) {
    this.request = request;
  }

  result(): RegionRings {
    if (!this.rings) throw new Error("Region operation incomplete");
    return this.rings;
  }

  advance(items: number, work: RetainedWorkLedger): { done: boolean } {
    const request = this.request;
    if (this.rings) return { done: true };
    if (request.kind === "resolve") {
      if (!request.nodes.length) return this.finish([]);
      if (!this.current && this.resolve.length < request.nodes.length) {
        const node = request.nodes[this.resolve.length]!;
        const operands: PathBooleanOperand[] = node.operands.map(operand => "node" in operand
          ? { segments: this.resolve[operand.node]!.result(), transform: [1, 0, 0, 1, 0, 0], tolerance: request.flatness, fillRule: "evenodd" } as PathBooleanOperand
          : { segments: operand.segments, transform: operand.transform, tolerance: request.flatness, fillRule: operand.fillRule } as PathBooleanOperand);
        this.current = new PathBooleanJob({ operation: node.operation, operands, epsilon: EPSILON, maxEdges: 65536, maxParameters: 262144, maxAtomicEdges: 65536, maxSegments: 65536, maxWork: MAX_WORK });
        this.resolve.push(this.current);
        return { done: false };
      }
      const child = this.resolve.at(-1)!;
      if (!child.advance(items, work).done) return { done: false };
      this.current = null;
      return this.resolve.length < request.nodes.length ? { done: false } : this.finish(ringsOf(child.result() as KernelSegment[]));
    }
    if (request.kind === "outline") return this.finish(decoratedOutline(request.segments as Parameters<typeof decoratedOutline>[0], request.transform, request.fillRule, request.stroke, request.flatness ?? 0.01));
    if (this.combine) {
      if (!this.combine.advance(items, work).done) return { done: false };
      const rings = this.offset!.trim(ringsOf(this.combine.result() as KernelSegment[]));
      if (!rings.length && this.offset!.keepsArea()) throw new Error("The outward offset came out empty and was not applied");
      return this.finish(rings);
    }
    this.offset ??= new OffsetBuilder(request.segments, request.fillRule, request.closed, request.distance, request.join, request.flatness);
    const resolution = this.offset.resolution();
    if (resolution) {
      if (!this.normalize) this.normalize = boolean(resolution);
      else if (this.normalize.advance(items, work).done) this.offset.accept(ringsOf(this.normalize.result() as KernelSegment[]));
      return { done: false };
    }
    if (!this.offset.advance()) return { done: false };
    this.combine = boolean(this.offset.plan());
    return { done: false };
  }

  private finish(rings: RegionRings): { done: true } {
    this.rings = rings;
    return { done: true };
  }
}
