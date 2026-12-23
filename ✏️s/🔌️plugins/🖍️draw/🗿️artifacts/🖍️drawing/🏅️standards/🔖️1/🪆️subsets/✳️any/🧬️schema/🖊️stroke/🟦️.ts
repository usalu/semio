export type StrokeCap = "butt" | "round" | "square";
export type StrokeJoin = "miter" | "round" | "bevel";
export type StrokeAlignment = "inside" | "outside";
export type StrokeArrowhead = "arrow" | "triangle" | "circle" | "square" | "bar";
/** 📐️ Miter limit of a stroke without an authored one. */
export const DEFAULT_MITER_LIMIT = 4;
/** 📏️ Largest authored miter limit admitted by the stroke outline kernel. */
export const MAX_MITER_LIMIT = 1000;

/** 🎯️ Reject unsupported stroke alignments at the document boundary. */
export function parseStrokeAlignment(value: unknown): StrokeAlignment {
  if (value === "inside" || value === "outside") return value;
  throw new Error("drawing.stroke.invalid-stroke-cap");
}

/** 🏹️ Reject unsupported arrowheads at the document boundary. */
export function parseStrokeArrowhead(value: unknown): StrokeArrowhead {
  if (value === "arrow" || value === "triangle" || value === "circle" || value === "square" || value === "bar") return value;
  throw new Error("drawing.stroke.invalid-stroke-cap");
}

/** 🎩️ Reject unsupported line caps at the document boundary. */
export function parseStrokeCap(value: unknown): StrokeCap {
  if (value === "butt" || value === "round" || value === "square") return value;
  throw new Error("drawing.stroke.invalid-stroke-cap");
}

/** 📐️ Reject unsupported line joins at the document boundary. */
export function parseStrokeJoin(value: unknown): StrokeJoin {
  if (value === "miter" || value === "round" || value === "bevel") return value;
  throw new Error("drawing.stroke.invalid-stroke-join");
}


/** 🎀️ The optional paint members of a stroke beyond colour, width, cap, join and dash pattern. */
export type StrokeDecorations<N = number> = { readonly miterLimit?: N; readonly dashOffset?: N; readonly align?: StrokeAlignment; readonly startArrow?: StrokeArrowhead; readonly endArrow?: StrokeArrowhead };

/** 🧺️ Copies exactly the authored decorations, leaving absent members absent. */
export function strokeDecorations<N>(stroke: StrokeDecorations<N>): StrokeDecorations<N> {
  return { ...(stroke.miterLimit === undefined ? {} : { miterLimit: stroke.miterLimit }), ...(stroke.dashOffset === undefined ? {} : { dashOffset: stroke.dashOffset }), ...(stroke.align === undefined ? {} : { align: stroke.align }), ...(stroke.startArrow === undefined ? {} : { startArrow: stroke.startArrow }), ...(stroke.endArrow === undefined ? {} : { endArrow: stroke.endArrow }) };
}
