const patterns = new Uint32Array(17);
for (let bits = 0; bits < 65536; bits++) {
  const hit = Array.from({ length: 16 }, (_, start) => Array.from({ length: 9 }, (_, i) => bits & (1 << ((start + i) % 16))).every(Boolean)).some(Boolean);
  if (hit) { let count = 0; for (let b = bits; b; b &= b - 1) count++; patterns[count]++; }
}
for (const threshold of [0.02, 0.04]) {
  let probability = 0;
  for (let center = -6; center <= 6; center++) {
    const p = Array.from({ length: 13 }, (_, i) => i - 6).filter(value => (value - center) / 255 > threshold).length / 13;
    probability += 2 * patterns.reduce((sum, count, k) => sum + count * p ** k * (1 - p) ** (16 - k), 0) / 13;
  }
  console.log(threshold, probability);
}
