export type Sample = {
  at: number;
  watts: number;
  on: boolean;
  safe: boolean;
  offline: boolean;
  idle: boolean;
  maintenance: boolean;
  quorum: boolean;
};

const minimumWindowMs = 300_000;
const maximumSampleGapMs = 45_000;

/** 🛡️ Determines whether fresh, continuous observations permit one recovery attempt for the current incident. */
export function decide(samples: Sample[], now: number, maxWatts: number, lastAttempt: number | null): "hold" | "cycle" {
  if (
    lastAttempt !== null || !Array.isArray(samples) ||
    !Number.isSafeInteger(now) || now < 0 || !Number.isFinite(maxWatts) || maxWatts < 0
  ) return "hold";

  let previous = -1;
  let start: number | null = null;
  for (const sample of samples) {
    if (
      !sample || !Number.isSafeInteger(sample.at) || sample.at <= previous || sample.at > now ||
      !Number.isFinite(sample.watts) || sample.watts < 0 ||
      typeof sample.on !== "boolean" || typeof sample.safe !== "boolean" ||
      typeof sample.offline !== "boolean" || typeof sample.idle !== "boolean" ||
      typeof sample.maintenance !== "boolean" || typeof sample.quorum !== "boolean"
    ) return "hold";

    if (sample.at - previous > maximumSampleGapMs) start = null;
    previous = sample.at;
    if (sample.on && sample.safe && sample.offline && sample.idle && !sample.maintenance && sample.quorum && sample.watts <= maxWatts) {
      start ??= sample.at;
    } else {
      start = null;
    }
  }

  return start !== null && previous - start >= minimumWindowMs && now - previous <= maximumSampleGapMs ? "cycle" : "hold";
}
