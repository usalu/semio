/** ⚖️ "Scale strokes and effects": lengths of the appearance under a transform; twin of the Rust module. Lengths are stored in layer units, so a transform scales them while the setting is on (the default); off stores them divided by the factor of the transform. */
import { MAX_EFFECT_BLUR, MAX_SHADOW_OFFSET } from "../../✨️compositing/🟦️.ts";

type Matrix = readonly [number, number, number, number, number, number];
export interface ScalableStroke { width: number; dash?: number[] | null; dashOffset?: number | null }
export interface ScalableCompositing { blur?: number | null; shadow?: { dx: number; dy: number; blur: number } | null }

const UNCHANGED = 1e-9;
const usable = (factor: number): boolean => Number.isFinite(factor) && factor > 0 && factor !== 1;
const clamp = (value: number, low: number, high: number): number => Math.min(high, Math.max(low, value));
const differs = <T>(next: T, source: T): T | null => (JSON.stringify(next) === JSON.stringify(source) ? null : next);

/** 📏️ `sqrt(|det|)` of the linear part; `null` for a matrix that is singular or not finite. */
export function transformFactor(matrix: Matrix): number | null {
  if (!matrix.every(Number.isFinite)) return null;
  const factor = Math.sqrt(Math.abs(matrix[0] * matrix[3] - matrix[1] * matrix[2]));
  return factor > 0 && Number.isFinite(factor) ? factor : null;
}

/** 🧮️ The factor to apply to the stored lengths of a layer that `matrix` is about to transform. */
export function storedFactor(matrix: Matrix, scaling: boolean): number {
  const factor = transformFactor(matrix), kept = factor === null ? 1 : 1 / factor;
  return scaling || Math.abs(kept - 1) <= UNCHANGED || !Number.isFinite(kept) ? 1 : kept;
}

/** 🖊️ The stroke with width, dashes and dash offset times `factor`; `null` when nothing changes. */
export function scaledStroke<T extends ScalableStroke>(stroke: T, factor: number): T | null {
  if (!usable(factor)) return null;
  const length = (value: number) => clamp(value * factor, -Number.MAX_VALUE, Number.MAX_VALUE);
  const next: T = { ...stroke, width: length(stroke.width) };
  if (stroke.dash) next.dash = stroke.dash.map(length);
  if (stroke.dashOffset !== undefined && stroke.dashOffset !== null) next.dashOffset = length(stroke.dashOffset);
  return differs(next, stroke);
}

/** ✨️ The effects with blur and shadow lengths times `factor`, held inside their admitted ranges. */
export function scaledCompositing<T extends ScalableCompositing>(compositing: T, factor: number): T | null {
  if (!usable(factor)) return null;
  const blur = (value: number) => clamp(value * factor, 0, MAX_EFFECT_BLUR);
  const offset = (value: number) => clamp(value * factor, -MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET);
  const next: T = { ...compositing };
  if (compositing.blur !== undefined && compositing.blur !== null) next.blur = blur(compositing.blur);
  if (compositing.shadow) next.shadow = { ...compositing.shadow, dx: offset(compositing.shadow.dx), dy: offset(compositing.shadow.dy), blur: blur(compositing.shadow.blur) };
  return differs(next, compositing);
}
