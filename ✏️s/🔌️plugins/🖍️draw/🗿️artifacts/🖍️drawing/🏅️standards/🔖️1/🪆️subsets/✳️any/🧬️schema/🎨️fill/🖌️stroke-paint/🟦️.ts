/** 🖌️ Fill edits applied to a stroke: a solid stroke is its colour, gradients and patterns are its paint; twin of the Rust module. */
import type { Color, Fill } from "../🖌️paint-model/🟦️.ts";
import { editFill, type FillEdit } from "../🟦️.ts";

/** 🖌️ The stroke fields a paint edit touches. */
export interface PaintedStroke {
  color: Color;
  paint?: Fill;
}

/** 👁️ What the stroke is painted with, read as a fill. */
export function strokeFill(stroke: PaintedStroke): Fill {
  return stroke.paint ?? { kind: "solid", color: [...stroke.color] };
}

/** ✍️ `stroke` after `edit`. A stroke is never unpainted; leaving a pattern for a solid colour restores the stroke's own colour. */
export function editStrokePaint<Stroke extends PaintedStroke>(stroke: Stroke, edit: FillEdit): Stroke {
  const source = strokeFill(stroke);
  const fill = edit.kind === "type" && edit.value === "none" ? null : editFill(source, edit);
  if (!fill) throw new Error("drawing.fill.stroke-needs-paint");
  const next = structuredClone(stroke);
  delete next.paint;
  if (fill.kind !== "solid") next.paint = fill;
  else if (source.kind !== "pattern") next.color = fill.color;
  return next;
}
