/** 🪞️ Declares the head divergence repair of the coordinator for its TypeScript consumers; the script itself stays a plain `.mjs`. */
export type HeadsHealRowV1 = Readonly<Record<string, any>>;
export type HeadsHealResultV1 = Readonly<{ idle: true }> | Readonly<{ idle: false; compared: number; findings: number; requested: number; skipped: number; reasons: Readonly<Record<string, number>>; rows: readonly HeadsHealRowV1[]; requests: readonly HeadsHealRowV1[] }>;
/** 📚️ The history of the given paths in the journals of every origin. */
export function headsHistoryV1(storeRoot: string, paths: readonly string[]): Map<string, readonly Readonly<{ hlc: string; origin: string; sha256?: string; operation: string }>[]>;
/** 🔎️ Whether the publisher of the fleet head attests it. */
export function headsAttestedV1(publisher: string, self: string, record: Readonly<{ sample: readonly Readonly<{ path: string; hlc: string }>[]; floor: string }> | undefined, path: string, hlc: string): "ok" | "missing";
/** 🧾️ The attempts of a path and stale content inside the window. */
export function headsAttemptsV1(state: HeadsHealRowV1 | undefined, key: string, nowMs: number): Readonly<{ attempts: number; lastMs: number | null; times: readonly number[] }>;
/** 🪞️ One round of the repair of the coordinator. */
export function headsHealRoundV1(input: HeadsHealRowV1): Promise<HeadsHealResultV1>;
