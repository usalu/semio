/** 🤏️ Two fingers since touch-down as one similarity, in logical canvas pixels from the canvas top left; twin of the Rust module. A matrix is `[a, b, c, d, e, f]` with `x' = a*x + c*y + e` and `y' = b*x + d*y + f`. */
export type PinchPoint = readonly [number, number];
export type PinchMatrix = readonly [number, number, number, number, number, number];
/** 🧭️ The motion since touch-down: the finger midpoint now, the scale, the unwrapped turn, the turn past the dead zone and the matrix. */
export interface PinchMotion { readonly midpoint: PinchPoint; readonly scale: number; readonly turn: number; readonly rotation: number; readonly matrix: PinchMatrix }
/** 🚚️ What one move adds: `matrix` takes `from` to `to`, the midpoints before and after it. */
export interface PinchViewMove { readonly matrix: PinchMatrix; readonly from: PinchPoint; readonly to: PinchPoint }

/** 🪫️ Turn that two fingers may drift before the content turns with them. */
export const ROTATION_DEAD_ZONE = Math.PI / 36;
const MINIMUM_SPAN = 8;
const IDENTITY: PinchMatrix = [1, 0, 0, 1, 0, 0];

const middle = ([a, b]: readonly [PinchPoint, PinchPoint]): PinchPoint => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
const product = (a: PinchMatrix, b: PinchMatrix): PinchMatrix => [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
const inverted = ([a, b, c, d, e, f]: PinchMatrix): PinchMatrix | null => {
  const determinant = a * d - b * c;
  const output: PinchMatrix = [d / determinant, -b / determinant, -c / determinant, a / determinant, (c * f - d * e) / determinant, (b * e - a * f) / determinant];
  return determinant !== 0 && output.every(Number.isFinite) ? output : null;
};

/** 🌱️ The motion at touch-down on `from`: nothing has moved. */
export function pinchStart(from: readonly [PinchPoint, PinchPoint]): PinchMotion {
  const midpoint = middle(from);
  return { midpoint: midpoint.every(Number.isFinite) ? midpoint : [0, 0], scale: 1, turn: 0, rotation: 0, matrix: IDENTITY };
}

/** 🤏️ The motion from the touch-down points `from` to the points `to`; `last` is the previous answer of this gesture. The equivalent turn nearest to its turn is taken, fingers too close to tell keep its scale and turn, and input that is not finite answers it. */
export function pinchMotion(from: readonly [PinchPoint, PinchPoint], to: readonly [PinchPoint, PinchPoint], last: PinchMotion, deadZone: number): PinchMotion {
  if (![...from.flat(), ...to.flat(), deadZone].every(Number.isFinite)) return last;
  const line = ([a, b]: readonly [PinchPoint, PinchPoint]): PinchPoint => [b[0] - a[0], b[1] - a[1]];
  const start = middle(from), midpoint = middle(to), before = line(from), after = line(to);
  const span = Math.hypot(...before), reach = Math.hypot(...after);
  let scale = last.scale, turn = last.turn;
  if (span >= MINIMUM_SPAN && reach >= MINIMUM_SPAN) {
    scale = reach / span;
    const raw = Math.atan2(after[1], after[0]) - Math.atan2(before[1], before[0]);
    turn = raw + 2 * Math.PI * Math.floor((turn - raw) / (2 * Math.PI) + 0.5);
  }
  const rotation = Math.sign(turn) * Math.max(Math.abs(turn) - Math.max(deadZone, 0), 0);
  const a = scale * Math.cos(rotation), b = scale * Math.sin(rotation);
  const matrix: PinchMatrix = [a, b, -b, a, midpoint[0] - (a * start[0] - b * start[1]), midpoint[1] - (b * start[0] + a * start[1])];
  return matrix.every(Number.isFinite) && inverted(matrix) ? { midpoint, scale, turn, rotation, matrix } : last;
}

/** 🚚️ The step from `previous` to `next`, so that the steps of a gesture multiply to its motion. */
export function pinchViewMove(previous: PinchMotion, next: PinchMotion): PinchViewMove {
  const back = inverted(previous.matrix);
  return { matrix: back ? product(next.matrix, back) : IDENTITY, from: previous.midpoint, to: next.midpoint };
}

/** 📄️ A screen motion as the same motion of the document under `view`, the full document-to-screen matrix. */
export function pinchDocumentMatrix(view: PinchMatrix, matrix: PinchMatrix): PinchMatrix | null {
  const back = inverted(view);
  if (!back) return null;
  const output = product(back, product(matrix, view));
  return output.every(Number.isFinite) ? output : null;
}
