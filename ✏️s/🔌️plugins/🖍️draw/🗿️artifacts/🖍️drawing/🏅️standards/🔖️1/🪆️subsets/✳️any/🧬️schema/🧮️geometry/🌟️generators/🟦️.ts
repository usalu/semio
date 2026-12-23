/** 🌟️ Drawing tool generators, the twin of the Rust module: drag constraints and the exact outlines of the parametric tools. */
import type { PathSegment } from "@semio-tech/framework/2d";

type Point = [number, number];

export const GENERATOR_UTILITIES = ["shapeRoundedRect", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral"] as const;

export interface GeneratorOptions { cornerRadius: number; polygonSides: number; starPoints: number; starInnerRatio: number; arcSweep: number; spiralTurns: number }

export const GENERATOR_DEFAULTS: GeneratorOptions = { cornerRadius: 12, polygonSides: 6, starPoints: 5, starInnerRatio: 0.5, arcSweep: 270, spiralTurns: 3 };

const bounded = (value: number, minimum: number, maximum: number, fallback: number) => Number.isFinite(value) ? Math.min(maximum, Math.max(minimum, value)) : fallback;

/** 📏️ Every parameter inside its admitted range. */
export function normalizeGeneratorOptions(options: GeneratorOptions): GeneratorOptions {
  const d = GENERATOR_DEFAULTS;
  return {
    cornerRadius: bounded(options.cornerRadius, 0, 100_000, d.cornerRadius),
    polygonSides: Math.round(bounded(options.polygonSides, 3, 64, d.polygonSides)),
    starPoints: Math.round(bounded(options.starPoints, 3, 64, d.starPoints)),
    starInnerRatio: bounded(options.starInnerRatio, 0.05, 0.95, d.starInnerRatio),
    arcSweep: bounded(options.arcSweep, 1, 360, d.arcSweep),
    spiralTurns: bounded(options.spiralTurns, 0.25, 32, d.spiralTurns),
  };
}

/** 📐️ The drag a creation tool draws: `constrained` squares a box or steps a line by 45°, `centered` mirrors about the press. */
export function constrainDrag(utility: string, start: Point, end: Point, constrained: boolean, centered: boolean): [Point, Point] {
  let delta: Point = [end[0] - start[0], end[1] - start[1]];
  if (constrained) {
    if (utility === "shapeLine") {
      const length = Math.hypot(...delta), angle = Math.round(Math.atan2(delta[1], delta[0]) / (Math.PI / 4)) * (Math.PI / 4);
      delta = [length * Math.cos(angle), length * Math.sin(angle)].map(value => Math.abs(value) < length * 1e-12 ? 0 : value) as Point;
    } else {
      const side = Math.max(Math.abs(delta[0]), Math.abs(delta[1]));
      delta = delta.map(value => value < 0 ? -side : side) as Point;
    }
  }
  return [centered ? [start[0] - delta[0], start[1] - delta[1]] : start, [start[0] + delta[0], start[1] + delta[1]]];
}

interface Ellipse { center: Point; radii: Point }

const onEllipse = ({ center, radii }: Ellipse, angle: number, factor: number): Point => [center[0] + radii[0] * factor * Math.cos(angle), center[1] + radii[1] * factor * Math.sin(angle)];

function ring(ellipse: Ellipse, corners: number, factor: (index: number) => number): PathSegment[] {
  const segments: PathSegment[] = Array.from({ length: corners }, (_, index) => ({ kind: index === 0 ? "move" : "line", to: onEllipse(ellipse, -Math.PI / 2 + Math.PI * 2 * index / corners, factor(index)) }) as PathSegment);
  return [...segments, { kind: "close" }];
}

function arc(ellipse: Ellipse, sweep: number): PathSegment[] {
  const pieces = Math.max(1, Math.ceil(sweep / 90)), step = sweep * (Math.PI / 180) / pieces, handle = 4 / 3 * Math.tan(step / 4);
  const tangent = (angle: number): Point => [-ellipse.radii[0] * Math.sin(angle), ellipse.radii[1] * Math.cos(angle)];
  const segments: PathSegment[] = [{ kind: "move", to: onEllipse(ellipse, -Math.PI / 2, 1) }];
  for (let piece = 0; piece < pieces; piece++) {
    const from = -Math.PI / 2 + step * piece, to = -Math.PI / 2 + step * (piece + 1);
    const start = onEllipse(ellipse, from, 1), end = onEllipse(ellipse, to, 1), out = tangent(from), back = tangent(to);
    segments.push({ kind: "cubic", ctrl1: [start[0] + out[0] * handle, start[1] + out[1] * handle], ctrl2: [end[0] - back[0] * handle, end[1] - back[1] * handle], to: end });
  }
  if (sweep >= 360) segments.push({ kind: "close" });
  return segments;
}

function spiral(ellipse: Ellipse, turns: number): PathSegment[] {
  const total = Math.PI * 2 * turns, pieces = Math.ceil(turns * 8), step = total / pieces;
  const at = (theta: number): [Point, Point] => {
    const factor = theta / total, angle = -Math.PI / 2 + theta;
    return [onEllipse(ellipse, angle, factor), [ellipse.radii[0] * (Math.cos(angle) / total - factor * Math.sin(angle)), ellipse.radii[1] * (Math.sin(angle) / total + factor * Math.cos(angle))]];
  };
  const segments: PathSegment[] = [{ kind: "move", to: ellipse.center }];
  for (let piece = 0; piece < pieces; piece++) {
    const [start, out] = at(step * piece), [end, back] = at(step * (piece + 1));
    segments.push({ kind: "cubic", ctrl1: [start[0] + out[0] * step / 3, start[1] + out[1] * step / 3], ctrl2: [end[0] - back[0] * step / 3, end[1] - back[1] * step / 3], to: end });
  }
  return segments;
}

function roundedRect(x: number, y: number, width: number, height: number, corner: number): PathSegment[] {
  const radius = Math.min(corner, width / 2, height / 2), right = x + width, bottom = y + height;
  const handle = radius * (1 - 4 / 3 * Math.tan(Math.PI / 8));
  const corners: [Point, Point, Point, Point][] = [
    [[right - radius, y], [right - handle, y], [right, y + handle], [right, y + radius]],
    [[right, bottom - radius], [right, bottom - handle], [right - handle, bottom], [right - radius, bottom]],
    [[x + radius, bottom], [x + handle, bottom], [x, bottom - handle], [x, bottom - radius]],
    [[x, y + radius], [x, y + handle], [x + handle, y], [x + radius, y]],
  ];
  let previous: Point = [x + radius, y];
  const segments: PathSegment[] = [{ kind: "move", to: previous }];
  for (const [enter, ctrl1, ctrl2, leave] of corners) {
    if (Math.hypot(enter[0] - previous[0], enter[1] - previous[1]) > 1e-9) segments.push({ kind: "line", to: enter });
    if (radius > 0) segments.push({ kind: "cubic", ctrl1, ctrl2, to: leave });
    previous = leave;
  }
  segments.push({ kind: "close" });
  return segments;
}

/** 🌟️ The outline a generator tool draws in the box of `start` and `end`, `null` for a box below one world unit. */
export function generatorSegments(utility: string, start: Point, end: Point, options: GeneratorOptions): PathSegment[] | null {
  const width = Math.abs(end[0] - start[0]), height = Math.abs(end[1] - start[1]);
  if (!(Number.isFinite(width) && Number.isFinite(height)) || (width < 1 && height < 1)) return null;
  const x = Math.min(start[0], end[0]), y = Math.min(start[1], end[1]);
  const ellipse: Ellipse = { center: [x + width / 2, y + height / 2], radii: [width / 2, height / 2] };
  const o = normalizeGeneratorOptions(options);
  switch (utility) {
    case "shapeRoundedRect": return roundedRect(x, y, width, height, o.cornerRadius);
    case "shapeRegularPolygon": return ring(ellipse, o.polygonSides, () => 1);
    case "shapeStar": return ring(ellipse, o.starPoints * 2, index => index % 2 === 0 ? 1 : o.starInnerRatio);
    case "shapeArc": return arc(ellipse, o.arcSweep);
    case "shapeSpiral": return spiral(ellipse, o.spiralTurns);
    default: return null;
  }
}
