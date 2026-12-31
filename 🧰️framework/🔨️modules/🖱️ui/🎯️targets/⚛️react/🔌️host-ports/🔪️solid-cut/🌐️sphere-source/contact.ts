/** 🎯️ Exact separation and coverage tests for numerically ambiguous spherical contact. */
import type { SphereCutSphere, SphereCutVector } from "../🌐️sphere-cut/🟦️.ts";

const bits = new DataView(new ArrayBuffer(8));
const fraction = (1n << 52n) - 1n;

function dyadic(value: number): { coefficient: bigint; exponent: number } {
  bits.setFloat64(0, value);
  const word = bits.getBigUint64(0);
  const encoded = Number((word >> 52n) & 2047n);
  const sign = word >> 63n ? -1n : 1n;
  const mantissa = (word & fraction) | (encoded ? 1n << 52n : 0n);
  return { coefficient: sign * mantissa, exponent: (encoded || 1) - 1075 };
}

function sharedUnits(values: readonly number[]): bigint[] {
  const numbers = values.map(dyadic);
  const exponent = Math.min(...numbers.filter(({ coefficient }) => coefficient !== 0n).map(value => value.exponent));
  return numbers.map(value => value.coefficient << BigInt(value.exponent - exponent));
}

/** 🪡️ Compares both squared lengths as exact integers in one shared binary scale. */
export function exactSphereContact(stock: SphereCutSphere, tool: SphereCutSphere): "separated" | "covered" | undefined {
  const values = [...stock.center, ...tool.center, stock.radius, tool.radius];
  if (!values.every(Number.isFinite) || !(stock.radius > 0) || !(tool.radius > 0)) return;
  const units = sharedUnits(values);
  const x = units[0]! - units[3]!, y = units[1]! - units[4]!, z = units[2]! - units[5]!;
  const distance = x * x + y * y + z * z;
  const a = units[6]!, b = units[7]!, sum = a + b, difference = b - a;
  if (distance >= sum * sum) return "separated";
  if (difference >= 0n && distance <= difference * difference) return "covered";
}

/** 📏️ Resolves whether a plane leaves a disk of positive area at an ambiguous sphere contact. */
export function planeMissesSphereInterior(sphere: SphereCutSphere, origin: SphereCutVector, normal: SphereCutVector): boolean {
  const values = [...sphere.center, ...origin, ...normal, sphere.radius];
  if (!values.every(Number.isFinite) || !(sphere.radius > 0) || normal.every(value => value === 0)) return false;
  const units = sharedUnits(values);
  const x = units[0]! - units[3]!, y = units[1]! - units[4]!, z = units[2]! - units[5]!;
  const nx = units[6]!, ny = units[7]!, nz = units[8]!, radius = units[9]!;
  const distance = x * nx + y * ny + z * nz;
  return distance * distance >= radius * radius * (nx * nx + ny * ny + nz * nz);
}

type ExactVector = readonly [bigint, bigint, bigint];

/** 🔺️ Certifies that the selected intersection of two coplanar circles is on a third circle. */
export function exactCircleTripleContact(first: SphereCutSphere, second: SphereCutSphere, third: SphereCutSphere, normal: SphereCutVector, side: -1 | 1): boolean {
  const values = [...first.center, ...second.center, ...third.center, ...normal, first.radius, second.radius, third.radius];
  if (!values.every(Number.isFinite) || !(first.radius > 0 && second.radius > 0 && third.radius > 0)) return false;
  const units = sharedUnits(values);
  const u: ExactVector = [units[3]! - units[0]!, units[4]! - units[1]!, units[5]! - units[2]!];
  const v: ExactVector = [units[6]! - units[0]!, units[7]! - units[1]!, units[8]! - units[2]!];
  const n: ExactVector = [units[9]!, units[10]!, units[11]!];
  const dot = (a: ExactVector, b: ExactVector) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  if (dot(n, u) !== 0n || dot(n, v) !== 0n || normal.every(value => value === 0)) return false;
  const uu = dot(u, u), vv = dot(v, v), uv = dot(u, v);
  if (!uu || !vv) return false;
  const a = units[12]!, b = units[13]!, c = units[14]!;
  const firstPlane = uu + a * a - b * b, secondPlane = vv + a * a - c * c;
  const determinant = uu * vv - uv * uv;
  if (determinant === 0n) return u.every((value, index) => firstPlane * v[index]! === secondPlane * value);
  const uWeight = firstPlane * vv - secondPlane * uv;
  const vWeight = secondPlane * uu - firstPlane * uv;
  const radiusNumerator = uWeight * uWeight * uu + 2n * uWeight * vWeight * uv + vWeight * vWeight * vv;
  if (radiusNumerator !== 4n * a * a * determinant * determinant) return false;
  const cross: ExactVector = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
  return BigInt(side) * vWeight * dot(n, cross) > 0n;
}
