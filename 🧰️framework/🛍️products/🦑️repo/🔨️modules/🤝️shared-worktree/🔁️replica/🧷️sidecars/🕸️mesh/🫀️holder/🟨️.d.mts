/** 🫀️ Declares the one liveness function of the fleet gate for its TypeScript consumers. */
export type HolderSeenV1 = Readonly<{ startMs: number; image: string }> | "gone" | "unknown";
export type HolderPortsV1 = Readonly<{ exists?: (pid: number) => boolean; read?: (pid: number) => HolderSeenV1; platform?: NodeJS.Platform; ageMs?: number; now?: () => number }>;
export const holderPolicyV1: Readonly<{ toleranceMilliseconds: number; heartbeatStaleMilliseconds: number; readTimeoutMilliseconds: number; images: RegExp }>;
export function holderParsePsV1(text: string): Readonly<{ startMs: number; image: string }> | null;
export function holderReadV1(pid: number, platform?: NodeJS.Platform, run?: (command: string, args: string[], options: object) => { status: number | null; stdout: string; stderr: string; error?: Error }): HolderSeenV1;
export function holderVerdictV1(record: Readonly<{ pid: number; startMs?: number | null }>, seen: HolderSeenV1, policy?: typeof holderPolicyV1): "alive" | "gone" | "foreign" | "unknown";
export function holderAliveV1(record: Readonly<{ pid: number; startMs?: number | null }> | null | undefined, ports?: HolderPortsV1): boolean;
export function holderOfLockV1(file: string, ports?: HolderPortsV1): Readonly<{ state: "absent" | "record" | "invalid" | "not-regular" | "unreadable"; pid: number | null; startMs: number | null; ageMs: number | null; alive: boolean }>;
