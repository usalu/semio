/**
 * 🔮️ Writes the feature crate's orientation fixture: inputs where the Apple C library's single-precision
 * trigonometry is not correctly rounded, with expected bits from `decimal.js` at 60 digits.
 * Usage (macOS): bun <this file>
 */
import { dlopen, FFIType as T } from "bun:ffi";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import Decimal from "decimal.js";

const libm = dlopen("libSystem.B.dylib", { atan2f: { args: [T.f32, T.f32], returns: T.f32 }, sinf: { args: [T.f32], returns: T.f32 }, cosf: { args: [T.f32], returns: T.f32 } }).symbols;
const Big = Decimal.clone({ precision: 60 });
const f = Math.fround;
const bits = (v: number) => "0x" + new Uint32Array(new Float32Array([v]).buffer)[0]!.toString(16).padStart(8, "0");
const step = (v: number, by: number) => {
  const a = new Float32Array([v]);
  new Int32Array(a.buffer)[0]! += by;
  return a[0]!;
};
const exact = (v: number) => new Big(v.toPrecision(60));
const round = (value: Decimal) => {
  const near = f(value.toNumber());
  return [step(near, -1), near, step(near, 1)].reduce((best, c) => (exact(c).minus(value).abs().lt(exact(best).minus(value).abs()) ? c : best), near);
};
let state = 1n;
const uniform = (span: number) => {
  state = BigInt.asUintN(64, state * 6364136223846793005n + 1442695040888963407n);
  return f((Number(state >> 40n) / 2 ** 24 - 0.5) * 2 * span);
};

const orientation: Record<string, string>[] = [];
const quadrants = new Map<string, number>();
while (orientation.length < 8) {
  const m01 = uniform(20), m10 = uniform(20), key = `${Math.sign(m01)},${Math.sign(m10)}`;
  const expected = round(Big.atan2(exact(m01), exact(m10))), apple = libm.atan2f(m01, m10);
  if (expected === apple || (quadrants.get(key) ?? 0) === 2) continue;
  quadrants.set(key, (quadrants.get(key) ?? 0) + 1);
  orientation.push({ m01: bits(m01), m10: bits(m10), angle: bits(expected), appleAtan2f: bits(apple) });
}

const steering: Record<string, string>[] = [];
while (steering.length < 8) {
  const angle = uniform(Math.PI);
  const sin = round(Big.sin(exact(angle))), cos = round(Big.cos(exact(angle)));
  if (sin === libm.sinf(angle) && cos === libm.cosf(angle)) continue;
  steering.push({ angle: bits(angle), sin: bits(sin), cos: bits(cos), appleSinf: bits(libm.sinf(angle)), appleCosf: bits(libm.cosf(angle)) });
}

const tauMax = 0.25;
const diffusion: Record<string, unknown>[] = [];
for (let n = 2; diffusion.length < 3; n++) {
  const t = f((tauMax * (n * n + n - 1)) / 3);
  const args = Array.from({ length: n }, (_, i) => f(f(f(Math.PI) * f(2 * i + 1)) / f(4 * n + 2)));
  if (args.every((a) => round(Big.cos(exact(a))) === libm.cosf(a))) continue;
  diffusion.push({ t: bits(t), tauMax: bits(tauMax), taus: args.map((a) => bits(f(tauMax / f(2 * round(Big.cos(exact(a))))))) });
}

const target = join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🌟️feature/🧪️tests/🧫️fixtures/🧭️orientation.json");
writeFileSync(target, JSON.stringify({ schema: "remodeling.feature.orientation.v1", orientation, steering, diffusion }, null, 2) + "\n");
console.log(orientation.length, steering.length, diffusion.length);
