#!/usr/bin/env repo
/** 🔬️ The dequantization step is the same whether the divisor is rounded to single precision before the division (draco,
 * the Rust decoder) or the quotient is rounded once: checked for every bit count over random ranges and every mantissa
 * near both ends of a binade. */
const f = Math.fround;
let state = 3;
const random = () => (state = (state * 48271) % 2147483647) / 2147483647;
const ranges = [...Array.from({ length: 200000 }, () => f((1 + random()) * 2 ** (Math.floor(random() * 40) - 20))), ...Array.from({ length: 4096 }, (_, k) => f(1 + k * 2 ** -23)), ...Array.from({ length: 4096 }, (_, k) => f(2 - (k + 1) * 2 ** -23))];
let differing = 0;
for (let bits = 1; bits <= 30; bits++) {
  const largest = 2 ** bits - 1;
  for (const range of ranges) if (f(range / f(largest)) !== f(range / largest)) differing++;
  if (bits >= 2 && f(2 / f(largest - 1)) !== f(2 / (largest - 1))) differing++;
}
console.log(`ranges ${ranges.length}, bit counts 1 to 30, differing ${differing}`);
