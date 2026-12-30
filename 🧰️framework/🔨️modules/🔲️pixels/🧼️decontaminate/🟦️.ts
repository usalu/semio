/** 🧼️ Twin of `🦀️.rs`: partly selected pixels take the colour of the fully selected ones nearby. */

export function decontaminate(pixels: Uint8Array, width: number, height: number, coverage: Uint8Array, radius: number): Uint8Array {
  if (pixels.length !== width * height * 4 || coverage.length !== width * height || !(Number.isInteger(radius) && radius >= 1 && radius <= 16)) throw new RangeError("invalid decontamination");
  const output = pixels.slice();
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = y * width + x;
    const own = coverage[at]!;
    if (own === 0 || own === 255) continue;
    const sum = [0, 0, 0, 0];
    for (let sy = Math.max(0, y - radius); sy <= Math.min(height - 1, y + radius); sy++) for (let sx = Math.max(0, x - radius); sx <= Math.min(width - 1, x + radius); sx++) {
      if (coverage[sy * width + sx] !== 255) continue;
      const from = (sy * width + sx) * 4;
      const alpha = pixels[from + 3]!;
      for (let c = 0; c < 3; c++) sum[c]! += pixels[from + c]! * alpha;
      sum[3]! += alpha;
    }
    if (sum[3] === 0) continue;
    for (let c = 0; c < 3; c++) {
      const foreground = Math.floor((sum[c]! + Math.floor(sum[3]! / 2)) / sum[3]!);
      output[at * 4 + c] = Math.floor((pixels[at * 4 + c]! * own + foreground * (255 - own) + 127) / 255);
    }
  }
  return output;
}
