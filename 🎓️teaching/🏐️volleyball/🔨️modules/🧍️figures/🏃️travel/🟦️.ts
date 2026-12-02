/** 🏃 Separate the player's horizontal court travel from short pelvis excursions during foot loading. */
export function courtTravel(samples: ArrayLike<number>, stepS: number): Float64Array {
  const count = samples.length;
  const last = count - 1;
  const filtered = Float64Array.from(samples);
  if (count < 3) return filtered;
  const sigmaS = 0.085;
  const radius = Math.min(last, Math.ceil(3 * sigmaS / stepS));
  const weights = Array.from({ length: radius }, (_, i) => Math.exp(-0.5 * ((i + 1) * stepS / sigmaS) ** 2));
  const total = 1 + 2 * weights.reduce((sum, w) => sum + w, 0);
  for (let frame = 0; frame <= last; frame++) {
    let value = samples[frame]!;
    for (let offset = 1; offset <= radius; offset++) {
      const left = frame - offset, right = frame + offset;
      const before = left < 0 ? samples[-left]! : samples[left]!;
      const after = right > last ? samples[2 * last - right]! : samples[right]!;
      value += weights[offset - 1]! * (before + after);
    }
    filtered[frame] = value / total;
  }
  const startOffset = samples[0]! - filtered[0]!, endOffset = samples[last]! - filtered[last]!;
  for (let frame = 0; frame <= last; frame++) {
    const u = frame / last, amount = u * u * (3 - 2 * u);
    filtered[frame] = filtered[frame]! + startOffset + (endOffset - startOffset) * amount;
  }
  return filtered;
}
