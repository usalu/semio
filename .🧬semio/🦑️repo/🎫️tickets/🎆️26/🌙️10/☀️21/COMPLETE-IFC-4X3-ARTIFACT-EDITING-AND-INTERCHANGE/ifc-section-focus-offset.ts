export function sectionFocusOffset(value: number, min: number, max: number): number {
 if (![value, min, max].every(Number.isFinite) || !(min < max) || value === min || value === max) return value;
 const roundedMin = Number(min.toPrecision(15)), roundedMax = Number(max.toPrecision(15));
 if (roundedMin === roundedMax) return value;
 if (value === roundedMin) return min;
 if (value === roundedMax) return max;
 return value;
}
