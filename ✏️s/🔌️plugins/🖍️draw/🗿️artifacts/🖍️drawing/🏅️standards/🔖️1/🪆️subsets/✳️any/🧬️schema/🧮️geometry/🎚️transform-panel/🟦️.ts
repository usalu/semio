/** 🎚️ The numbers of the transform panel: unit arithmetic, the nine reference points and the world matrix one edited
 * field asks for. */

export const UNITS = [["px", 1], ["mm", 96 / 25.4], ["pt", 96 / 72]] as const;
export const SMALL_STEPS = [0.1, 0.5, 1, 2, 5] as const;
export const LARGE_STEPS = [5, 10, 20, 50, 100] as const;

export type PanelOptions = { reference: number; lock: boolean; unit: string; small: number; large: number };
type Matrix = [number, number, number, number, number, number];

/** 📖️ The options named by `ids`; an unknown id is ignored. */
export function panelOptions(ids: readonly string[]): PanelOptions {
  const options: PanelOptions = { reference: 0, lock: false, unit: "px", small: 1, large: 10 };
  for (const id of ids) {
    const at = id.indexOf(":"), name = id.slice(0, at), value = id.slice(at + 1);
    if (name === "reference" && /^[0-8]$/.test(value)) options.reference = Number(value);
    if (name === "lock") options.lock = value === "true";
    if (name === "unit" && UNITS.some(([unit]) => unit === value)) options.unit = value;
    if (name === "small") options.small = SMALL_STEPS.find((step) => String(step) === value) ?? options.small;
    if (name === "large") options.large = LARGE_STEPS.find((step) => String(step) === value) ?? options.large;
  }
  return options;
}

/** 🆔️ The ids that hold `options`, one per setting. */
export function optionIds(options: PanelOptions): string[] {
  return [`reference:${options.reference}`, `lock:${options.lock}`, `unit:${options.unit}`, `small:${options.small}`, `large:${options.large}`];
}

/** 🧮️ The value `source` asks for, in drawing units; see the Rust twin for the grammar. */
export function evaluate(source: string, current: number, unit: string | null): number | null {
  const text = source.trim();
  if (text.length === 0 || text.length > 64 || !/^[\x00-\x7f]+$/.test(text)) return null;
  const factor = unit === null ? null : (UNITS.find(([name]) => name === unit)?.[1] ?? Number.NaN);
  const scale = factor ?? 1, present = current / scale;
  let at = 0;
  const peek = (): string => {
    while (/\s/.test(text[at] ?? "")) at += 1;
    return text[at] ?? "";
  };
  const take = (expected: string): string | null => {
    const next = peek();
    if (next === "" || !expected.includes(next)) return null;
    at += 1;
    return next;
  };
  const atom = (): number | null => {
    if (take("-")) { const value = atom(); return value === null ? null : -value; }
    if (take("(")) { const value = sum(null); return value !== null && take(")") ? value : null; }
    peek();
    const digits = /^[0-9.,]*/.exec(text.slice(at))![0];
    at += digits.length;
    const normal = digits.replaceAll(",", ".");
    if (!/^(\d+\.?\d*|\.\d+)$/.test(normal)) return null;
    const number = Number(normal);
    if (take("%")) return (number / 100) * present;
    peek();
    const named = UNITS.find(([name]) => text.startsWith(name, at));
    if (!named) return number;
    if (factor === null) return null;
    at += named[0].length;
    return (number * named[1]) / factor;
  };
  const product = (first: number | null): number | null => {
    let value = first ?? atom();
    for (let operator = value === null ? null : take("*/"); operator; operator = take("*/")) {
      const next = atom();
      if (next === null || value === null) return null;
      value = operator === "*" ? value * next : value / next;
    }
    return value;
  };
  const sum = (first: number | null): number | null => {
    let value = product(first);
    for (let operator = value === null ? null : take("+-"); operator; operator = take("+-")) {
      const next = product(null);
      if (next === null || value === null) return null;
      value += operator === "+" ? next : -next;
    }
    return value;
  };
  let value: number | null;
  if (text.startsWith("+")) {
    at = 1;
    const added = sum(null);
    value = added === null ? null : present + added;
  } else value = sum(text.startsWith("*") || text.startsWith("/") ? present : null);
  if (value === null || peek() !== "" || !Number.isFinite(value * scale)) return null;
  return value * scale;
}

/** 📍️ One of the nine points of `[x, y, width, height]`, row by row from the top left. */
export function referencePoint([x, y, width, height]: readonly number[], reference: number): [number, number] {
  return [x! + (width! * (reference % 3)) / 2, y! + (height! * Math.floor(reference / 3)) / 2];
}

/** ↗️ The world matrix that makes `field` of the selection read `value`, keeping the reference point of `bounds`. */
export function panelMatrix(field: string, bounds: readonly number[], reference: number, lock: boolean, value: number): Matrix | null {
  const [x, y] = referencePoint(bounds, reference);
  let matrix: Matrix;
  if (field === "x") matrix = [1, 0, 0, 1, value - x, 0];
  else if (field === "y") matrix = [1, 0, 0, 1, 0, value - y];
  else if (field === "width" || field === "height") {
    const extent = bounds[field === "width" ? 2 : 3]!;
    if (extent <= 0 || value === 0) return null;
    const factor = value / extent, other = lock ? Math.abs(factor) : 1;
    const [across, down] = field === "width" ? [factor, other] : [other, factor];
    matrix = [across, 0, 0, down, x * (1 - across), y * (1 - down)];
  } else if (field === "rotation") {
    const radians = (value * Math.PI) / 180, sin = Math.sin(radians), cos = Math.cos(radians);
    matrix = [cos, sin, -sin, cos, x - cos * x + sin * y, y - sin * x - cos * y];
  } else if (field === "skew") {
    if (Math.abs(value) >= 89.9) return null;
    const slope = Math.tan((value * Math.PI) / 180);
    matrix = [1, 0, slope, 1, -slope * y, 0];
  } else return null;
  return matrix.every(Number.isFinite) ? matrix : null;
}
