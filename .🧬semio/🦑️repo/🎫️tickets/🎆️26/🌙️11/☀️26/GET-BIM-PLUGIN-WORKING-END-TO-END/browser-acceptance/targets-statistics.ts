/** 📊️ The numbers of `targets.ts` without a browser: quartiles by linear interpolation between ranks (Hyndman and Fan type 7, as `d3-array` `quantile`) and the verdict on which React build a page runs. */
export type Spread = Readonly<{ n: number; min: number | null; q1: number | null; median: number | null; q3: number | null; max: number | null }>;
export type ReactSeen = Readonly<{ renderers: readonly Readonly<{ bundleType: number; version: string; rendererPackageName: string }>[]; developmentModules: readonly string[] }>;
export type ReactBuild = "production" | "development" | "mixed" | "unknown";

/** 📐️ The value at share `share` of the samples, `null` without samples. */
export function quantile(samples: readonly number[], share: number): number | null {
  if (!samples.length) return null;
  const sorted = [...samples].sort((left, right) => left - right);
  const rank = (sorted.length - 1) * share, low = Math.floor(rank), high = Math.ceil(rank);
  return sorted[low]! + (sorted[high]! - sorted[low]!) * (rank - low);
}

/** 🎻️ Count, extremes, median and quartiles. */
export function spread(samples: readonly number[]): Spread {
  return { n: samples.length, min: quantile(samples, 0), q1: quantile(samples, 0.25), median: quantile(samples, 0.5), q3: quantile(samples, 0.75), max: quantile(samples, 1) };
}

/** ⚖️ `production` only when React itself registered every renderer as a production bundle and no development module of React was served beside them. */
export function reactBuild(seen: ReactSeen): ReactBuild {
  const types = new Set(seen.renderers.map((renderer) => renderer.bundleType));
  if (!types.size) return "unknown";
  if (types.size === 1 && types.has(1)) return "development";
  if (types.size === 1 && types.has(0)) return seen.developmentModules.length ? "mixed" : "production";
  return "mixed";
}
