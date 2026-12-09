import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";
/** 📐️ The `q` quantile with linear interpolation between closest ranks (R-7, the NumPy and d3 default). */
export function quantileR7V1(values: readonly number[], q: number): number {
  if (!values.length) throw refuseNativeBuildV1("failed","admission.quantile-of-no-values");
  const sorted = [...values].sort((left, right) => left - right), position = (sorted.length - 1) * q, lower = Math.floor(position);
  return lower + 1 >= sorted.length ? sorted[lower]! : sorted[lower]! + (position - lower) * (sorted[lower + 1]! - sorted[lower]!);
}
