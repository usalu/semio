export interface TorusCutArc {
  readonly lower: number;
  readonly upper: number;
  readonly full: boolean;
  readonly product: (from: number, to: number) => readonly [number, number, number, number];
}

type Factor = { value: (v: number) => number; speed: number; bend: number; ceiling: number };
type Wave = { base: number; cosine: number; sine: number; amplitude: number; low?: number; high?: number };
const tau = 2 * Math.PI;
const epsilon = 64 * Number.EPSILON;
const mod = (x: number) => ((x % tau) + tau) % tau;
const sincHalf = (x: number) => Math.abs(x) < 1e-4 ? 0.5 - x * x / 48 + x ** 4 / 3840 : Math.sin(x / 2) / x;

function wave(base: number, cosine: number, sine: number): Wave | null | undefined {
  const amplitude = Math.hypot(cosine, sine);
  if (!Number.isFinite(base) || !Number.isFinite(amplitude)) return undefined;
  if (amplitude === 0) return base > 0 ? { base, cosine, sine, amplitude } : base < 0 ? null : undefined;
  const distance = Math.abs(base) - amplitude;
  if (Math.abs(distance) <= epsilon * Math.max(Math.abs(base), amplitude)) return undefined;
  if (base > amplitude) return { base, cosine, sine, amplitude };
  if (base < -amplitude) return null;
  const center = Math.atan2(sine, cosine);
  const half = Math.acos(-base / amplitude);
  const low = mod(center - half);
  return { base, cosine, sine, amplitude, low, high: low + 2 * half };
}

function arc(lower: number, upper: number, waves: readonly Wave[], full: boolean): TorusCutArc {
  const factors: Factor[] = [];
  let scale = 1;
  for (const w of waves) {
    if (w.low === undefined || w.high === undefined) {
      factors.push({ value: v => w.base + w.cosine * Math.cos(v) + w.sine * Math.sin(v), speed: w.amplitude, bend: w.amplitude, ceiling: w.base + w.amplitude });
      continue;
    }
    const shift = Math.round(((lower + upper) / 2 - (w.low + w.high) / 2) / tau) * tau;
    const low = w.low + shift;
    const high = w.high + shift;
    scale *= 2 * w.amplitude;
    const left = Math.abs(low - lower) <= epsilon * tau;
    const right = Math.abs(high - upper) <= epsilon * tau;
    factors.push(left
      ? { value: v => sincHalf(v - lower), speed: 1 / 8, bend: 1 / 24, ceiling: 0.5 }
      : { value: v => Math.sin((v - low) / 2), speed: 0.5, bend: 0.25, ceiling: 1 });
    factors.push(right
      ? { value: v => sincHalf(upper - v), speed: 1 / 8, bend: 1 / 24, ceiling: 0.5 }
      : { value: v => Math.sin((high - v) / 2), speed: 0.5, bend: 0.25, ceiling: 1 });
  }
  return { lower, upper, full, product: (from, to) => {
    const middle = (from + to) / 2;
    const radius = Math.abs(to - from) / 2;
    let min = scale, max = scale, speed = 0, bend = 0;
    for (const factor of factors) {
      const value = factor.value(middle);
      const lo = radius === 0 ? value : Math.max(0, value - factor.speed * radius);
      const hi = radius === 0 ? value : Math.min(factor.ceiling, value + factor.speed * radius);
      bend = bend * hi + 2 * speed * factor.speed + max * factor.bend;
      speed = speed * hi + max * factor.speed;
      min *= lo;
      max *= hi;
    }
    return [min, max, speed, bend];
  } };
}

export function torusCutIntervals(major: number, minor: number, radial: number, axial: number, depth: number): readonly TorusCutArc[] | undefined {
  if (![major, minor, radial, axial, depth].every(Number.isFinite) || major <= 0 || minor <= 0 || radial <= 0) return undefined;
  const a = wave(radial * major + depth, radial * minor, -axial * minor);
  const b = wave(radial * major - depth, radial * minor, axial * minor);
  if (a === undefined || b === undefined) return undefined;
  if (a === null || b === null) return [];
  const waves = [a, b];
  const bounded = waves.filter(w => w.low !== undefined);
  if (bounded.length === 0) return [arc(0, tau, waves, true)];
  const first = bounded[0];
  if (bounded.length === 1) return [arc(first.low!, first.high!, waves, false)];
  const second = bounded[1];
  const result: TorusCutArc[] = [];
  for (let shift = -2; shift <= 2; shift++) {
    const low = second.low! + shift * tau;
    const high = second.high! + shift * tau;
    const lower = Math.max(first.low!, low);
    const upper = Math.min(first.high!, high);
    if (Math.abs(first.low! - low) <= epsilon * tau || Math.abs(first.high! - high) <= epsilon * tau || Math.abs(lower - upper) <= epsilon * tau) return undefined;
    if (lower < upper) result.push(arc(lower, upper, waves, false));
  }
  return result;
}
