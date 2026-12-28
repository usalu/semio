export function filledInterior(
  pixels: Uint8Array | Uint8ClampedArray,
  width: number,
  height: number,
  color: readonly number[],
  tolerance: number,
  radius: number,
): { x: number; y: number } | undefined;
