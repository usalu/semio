/** 🌀️ Point samples of the splines the curve commits build, equally spaced in the curve parameter: the uniform B-spline over a control polygon and the centripetal cubic through a point chain, as the Rust brep engine defines them. */

type Point = readonly [number, number, number];

interface Spline {
  readonly knots: readonly number[];
  readonly controls: readonly Point[];
  readonly degree: number;
}

const COINCIDENT = 1e-9;
const PASSES_WITHIN = 1e-6;
const SAMPLE_LIMIT = 256;
const MAX_DEGREE = 5;

const gap = (a: Point, b: Point): number => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

function clampedKnots(count: number, degree: number): number[] {
  const interior = count - degree - 1;
  return [...Array<number>(degree + 1).fill(0), ...Array.from({ length: interior }, (_, i) => (i + 1) / (interior + 1)), ...Array<number>(degree + 1).fill(1)];
}

/** 🔁️ Unit spaced knots of a closed spline of `count` distinct controls; its domain is `0..count`. */
function periodicKnots(count: number, degree: number): number[] {
  return Array.from({ length: count + 2 * degree + 1 }, (_, i) => i - degree);
}

function spanOf(knots: readonly number[], degree: number, u: number): number {
  let span = degree;
  while (span < knots.length - degree - 2 && u >= knots[span + 1]!) span += 1;
  return span;
}

/** 📈️ The `degree + 1` basis values that are not zero at `u` in `span`. */
function basisAt(knots: readonly number[], degree: number, span: number, u: number): number[] {
  const values = [1];
  for (let order = 1; order <= degree; order++) {
    let carried = 0;
    for (let r = 0; r < order; r++) {
      const right = knots[span + r + 1]! - u;
      const left = u - knots[span + 1 - order + r]!;
      const share = values[r]! / (right + left);
      values[r] = carried + right * share;
      carried = left * share;
    }
    values[order] = carried;
  }
  return values;
}

function evaluate(spline: Spline, u: number): [number, number, number] {
  const span = spanOf(spline.knots, spline.degree, u);
  const out: [number, number, number] = [0, 0, 0];
  basisAt(spline.knots, spline.degree, span, u).forEach((weight, i) => {
    const control = spline.controls[span - spline.degree + i]!;
    for (let axis = 0; axis < 3; axis++) out[axis]! += weight * control[axis]!;
  });
  return out;
}

function solve(matrix: number[][], rows: [number, number, number][]): [number, number, number][] {
  const size = rows.length;
  for (let column = 0; column < size; column++) {
    let pivot = column;
    for (let row = column + 1; row < size; row++) if (Math.abs(matrix[row]![column]!) > Math.abs(matrix[pivot]![column]!)) pivot = row;
    [matrix[column], matrix[pivot]] = [matrix[pivot]!, matrix[column]!];
    [rows[column], rows[pivot]] = [rows[pivot]!, rows[column]!];
    for (let row = column + 1; row < size; row++) {
      const factor = matrix[row]![column]! / matrix[column]![column]!;
      if (factor === 0) continue;
      for (let k = column; k < size; k++) matrix[row]![k]! -= factor * matrix[column]![k]!;
      for (let axis = 0; axis < 3; axis++) rows[row]![axis]! -= factor * rows[column]![axis]!;
    }
  }
  const out = Array.from({ length: size }, (): [number, number, number] => [0, 0, 0]);
  for (let row = size - 1; row >= 0; row--) {
    for (let axis = 0; axis < 3; axis++) {
      let rest = rows[row]![axis]!;
      for (let k = row + 1; k < size; k++) rest -= matrix[row]![k]! * out[k]![axis]!;
      out[row]![axis] = rest / matrix[row]![row]!;
    }
  }
  return out;
}

/** 🎯️ The centripetal spline through every point, with the parameters at which it passes them. */
function through(points: readonly Point[], closed: boolean): { readonly spline: Spline; readonly parameters: readonly number[] } {
  const count = points.length;
  const degree = Math.min(3, count - 1);
  const steps = Array.from({ length: closed ? count : count - 1 }, (_, i) => Math.sqrt(gap(points[i]!, points[(i + 1) % count]!)));
  const total = steps.reduce((sum, step) => sum + step, 0);
  let walked = 0;
  const parameters = points.map((_, i) => {
    walked += i === 0 ? 0 : steps[i - 1]!;
    return closed ? (walked / total) * count : i === count - 1 ? 1 : walked / total;
  });
  const knots = closed
    ? periodicKnots(count, degree)
    : [...Array<number>(degree + 1).fill(0), ...Array.from({ length: count - degree - 1 }, (_, j) => parameters.slice(j + 1, j + 1 + degree).reduce((sum, u) => sum + u, 0) / degree), ...Array<number>(degree + 1).fill(1)];
  const matrix = parameters.map((u) => {
    const row = Array<number>(count).fill(0);
    const span = spanOf(knots, degree, u);
    basisAt(knots, degree, span, u).forEach((value, i) => {
      row[(span - degree + i) % count]! += value;
    });
    return row;
  });
  const controls = solve(matrix, points.map((point): [number, number, number] => [...point]));
  return { spline: { knots, degree, controls: closed ? [...controls, ...controls.slice(0, degree)] : controls }, parameters };
}

function sample(spline: Spline, count: number, closed: boolean): [number, number, number][] {
  const low = spline.knots[spline.degree]!;
  const high = spline.knots[spline.knots.length - spline.degree - 1]!;
  const out = Array.from({ length: count }, (_, i) => evaluate(spline, i === count - 1 ? high : low + ((high - low) * i) / (count - 1)));
  if (closed) out[count - 1] = [...out[0]!];
  return out;
}

const admits = (points: readonly Point[], closed: boolean, count: number, least: number): boolean => count >= 2 && count <= SAMPLE_LIMIT && points.length >= Math.max(least, closed ? 3 : 2);

/** 🎛️ `count` samples of the uniform B-spline of `degree` over the control `points`, clamped when open, periodic when `closed`. */
export function bsplinePoints(points: readonly Point[], degree: number, closed: boolean, count: number): [number, number, number][] | null {
  if (degree < 1 || degree > MAX_DEGREE || !admits(points, closed, count, degree + 1)) return null;
  const spline: Spline = closed ? { knots: periodicKnots(points.length, degree), degree, controls: [...points, ...points.slice(0, degree)] } : { knots: clampedKnots(points.length, degree), degree, controls: points };
  return sample(spline, count, closed);
}

/** 🌊️ `count` samples of the centripetal cubic (lower for fewer than four points) through every point of `points`, periodic when `closed`. */
export function interpolatedPoints(points: readonly Point[], closed: boolean, count: number): [number, number, number][] | null {
  if (!admits(points, closed, count, 2)) return null;
  const repeats = points.some((point, i) => i > 0 && gap(points[i - 1]!, point) <= COINCIDENT) || (closed && gap(points[0]!, points[points.length - 1]!) <= COINCIDENT);
  if (repeats) return null;
  const { spline, parameters } = through(points, closed);
  return parameters.every((u, i) => gap(evaluate(spline, u), points[i]!) <= PASSES_WITHIN) ? sample(spline, count, closed) : null;
}
