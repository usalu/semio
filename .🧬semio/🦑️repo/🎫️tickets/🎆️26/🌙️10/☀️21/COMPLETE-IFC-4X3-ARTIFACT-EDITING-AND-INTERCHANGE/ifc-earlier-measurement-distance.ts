export function measurementDistance(first: readonly number[], second: readonly number[], scale: number | undefined): number | undefined {
 if (scale === undefined || !Number.isFinite(scale) || scale <= 0) return undefined;
 const source = Math.hypot(second[0]! - first[0]!, second[1]! - first[1]!, second[2]! - first[2]!);
 const distance = source * scale;
 return Number.isFinite(distance) && (source === 0 || distance > 0) ? distance : undefined;
}
