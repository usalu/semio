/** 🧬️ Shared Puzzle 5D generator preferences. */
export interface Puzzle5dConfig {
  /** 🪣️ @state config */
  fillCount: number;
  /** 🤝️ @state config */
  contactTolerance: number;
  /** 🧲️ @state config */
  proximityRadius: number;
  /** 🌊️ @state config */
  chunkSize: number;
  /** 🏋️ @state config */
  objectKindWeights: Record<string, number>;
  /** 🌪️ @state config */
  vortexKindWeights: Record<string, number>;
}

export class Puzzle5dConfigGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) { super(`${at}: ${why}`);this.at=at;this.why=why; }
}

const record = (value: unknown, at: string): Readonly<Record<string, unknown>> => {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Puzzle5dConfigGuardRefusal(at, "value is not an object");
  return value as Record<string, unknown>;
};

const finite = (value: unknown, at: string): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) throw new Puzzle5dConfigGuardRefusal(at, "value is not a finite number");
  return value;
};

const count = (value: unknown, at: string): number => {
  if (typeof value !== "number" || !Number.isInteger(value) || value < 0) throw new Puzzle5dConfigGuardRefusal(at, "value is not a non-negative integer");
  return value;
};

const weights = (value: unknown, at: string): Record<string, number> => Object.fromEntries(Object.entries(record(value, at)).map(([key, item]) => [key, finite(item, `${at}.${key}`)]));

export function parsePuzzle5dConfig(value: unknown, at = "$"): Puzzle5dConfig {
  const row = record(value, at);
  return { fillCount: count(row.fillCount, `${at}.fillCount`), contactTolerance: finite(row.contactTolerance, `${at}.contactTolerance`), proximityRadius: finite(row.proximityRadius, `${at}.proximityRadius`), chunkSize: finite(row.chunkSize, `${at}.chunkSize`), objectKindWeights: weights(row.objectKindWeights, `${at}.objectKindWeights`), vortexKindWeights: weights(row.vortexKindWeights, `${at}.vortexKindWeights`) };
}
