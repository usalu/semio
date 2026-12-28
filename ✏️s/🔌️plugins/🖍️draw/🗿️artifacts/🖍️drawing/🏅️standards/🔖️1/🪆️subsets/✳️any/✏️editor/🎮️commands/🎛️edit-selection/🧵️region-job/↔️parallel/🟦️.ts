/** ↔️ The one-sided offset of open paths as `offsetPath` applies it: offset, then fitted back to curves. Twin of the Rust step. */
import { ParallelJob, type ParallelJoin } from "../../../../../🧬️schema/🧮️geometry/↔️parallel/🟦️.ts";
import { contours } from "../../../../../🧬️schema/🧮️geometry/🪡️contours/🟦️.ts";
import { parseStrokeJoin } from "../../../../../🧬️schema/🖊️stroke/🟦️.ts";
import { simplifyPath } from "../../../../../🧬️schema/🧮️geometry/〰️fitting/🟦️.ts";
import type { PathGeometrySegment as Segment } from "../../../../../🧬️schema/🟦️.ts";

export class Parallel {
  private job: ParallelJob | null;
  segments: Segment[] = [];
  private readonly tolerance: number;
  constructor(segments: readonly Segment[], distance: number, join: ParallelJoin, tolerance: number) {
    this.tolerance = tolerance;
    this.job = new ParallelJob(segments, distance, join, tolerance);
  }
  /** ▶️ Trims some raw edges, and fits the result once they are done. */
  advance(): boolean {
    if (this.job?.advance(32)) { this.segments = simplifyPath(this.job.finish() as never, this.tolerance) as Segment[]; this.job = null; }
    return this.job === null;
  }
  progress(): [number, number] { return this.job?.progress() ?? [1, 1]; }
}

/** 🎯️ The job for one path in drawing coordinates, or `null` when its region offset applies: closed or the capsule outline. */
export function gatherParallel(segments: readonly Segment[], side: string, distance: number, join: string, tolerance: number): Parallel | null {
  if (side !== "oneSide") return null;
  if (!Number.isFinite(distance) || distance === 0 || Math.abs(distance) > 1e6) throw new Error("drawing.input.distance");
  const drawn = contours(segments).filter(contour => contour.edges.length);
  if (!drawn.length) throw new Error("drawing.path.no-edges");
  if (drawn.some(contour => contour.closed)) return null;
  return new Parallel(segments, distance, parseStrokeJoin(join), tolerance);
}
