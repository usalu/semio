export declare const guardedProbePolicyV1: Readonly<{ graceMilliseconds: number; deadlineMilliseconds: number; maximumBytes: number }>;
export declare const probeGuardV1: string;
export declare function guardedProgramV1(body: string, deadlineMs?: number): string;
export declare function guardedToolProgramV1(command: string, args: readonly string[], deadlineMs?: number): string;
export declare function guardedSpawnSyncV1(command: string, args: readonly string[], options?: Readonly<{ timeout?: number; maxBuffer?: number; env?: Readonly<Record<string, string | undefined>>; cwd?: string }>): Readonly<{ status: number | null; signal: string | null; stdout: string; stderr: string; error?: Error & { code?: string } }>;
