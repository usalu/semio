/** 💡️ Counts the lit-side response and unchanged unlit control in two RGB viewport frames. */
export function comparePunctualLightFrames(off: Uint8Array, on: Uint8Array, width: number) {
  if (!Number.isInteger(width) || width < 2 || off.length !== on.length || !off.length || off.length % (width * 3) !== 0) {
    throw new Error("Spotlight samples must be equal-sized RGB frames");
  }
  let litPixels = 0;
  let greenPixels = 0;
  let stableGreenPixels = 0;
  for (let at = 0; at < off.length; at += 3) {
    const red = on[at]! - off[at]!;
    const green = on[at + 1]! - off[at + 1]!;
    const blue = on[at + 2]! - off[at + 2]!;
    if ((at / 3) % width >= width / 2) {
      if (0.2126 * red + 0.7152 * green + 0.0722 * blue >= 6) litPixels++;
    } else if (off[at + 1]! - Math.max(off[at]!, off[at + 2]!) >= 48) {
      greenPixels++;
      if (Math.max(Math.abs(red), Math.abs(green), Math.abs(blue)) <= 3) stableGreenPixels++;
    }
  }
  return { litPixels, greenPixels, stableGreenPixels };
}
