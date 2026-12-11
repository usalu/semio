/** 🥾️ Declares the boot program of the replica daemon for its TypeScript consumers; the boot program itself stays a plain script that is installed outside every worktree. */
export const bootVersionV1: number;
/** 🧭️ Where the module lives below the repository root. */
export const moduleRelativeV1: string;
/** ⏱️ The limits of the boot loop in milliseconds. */
export interface EntryLimitsV1 { readonly earlyMs: number; readonly readyMs: number; readonly silentMs: number; readonly killMs: number; readonly graceMs: number; readonly pollMs: number; readonly backoffMs: number; readonly backoffMaxMs: number; readonly storeMs: number; readonly refuseMs: number; readonly gateMs: number; readonly gateRetryMs: number; }
/** 🥾️ What one boot loop needs: the installed entry directory, the worktree, the module path below it, the store root, the environment of the daemon, the limits, the daemon arguments and the log sink. */
export interface BootContextV1 { readonly entry: string; readonly worktree: string; readonly moduleRel: string; readonly storeRoot: () => string | undefined; readonly environment: Readonly<Record<string, string | undefined>>; readonly limits: EntryLimitsV1; readonly args: readonly string[]; readonly say: (line: string) => unknown; }
/** 📂️ The per-account directory of the installed boot program. */
export function entryDirectoryV1(env?: Readonly<Record<string, string | undefined>>, platform?: string, home?: string): string;
/** ⏱️ The limits in milliseconds, each overridable by `SEMIO_FLEET_ENTRY_<NAME>`. */
export function limitsV1(env?: Readonly<Record<string, string | undefined>>): EntryLimitsV1;
/** 🥾️ The boot loop: it resolves to the exit code of the boot program once it is stopped. */
export function runBootV1(context: BootContextV1, signal: AbortSignal): Promise<number>;
/** 🧪️ Proves the boot program on throwaway directories; resolves to `undefined` when it holds, else to the reason. */
export function selfTestV1(): Promise<string | undefined>;
/** 🔍️ Checks the installed files against `entry.json`: the list of problems, empty when the installation is intact. */
export function verifyV1(entry: string): string[];
/** 📥️ The outcome of one installation. */
export interface InstallResultV1 { readonly action: string; readonly version: number; readonly reason?: string; readonly installed?: number; readonly changed?: boolean; }
/** 📥️ Installs the boot program of this directory into `entry`. */
export function installV1(options: Readonly<{ entry: string; worktree: string; store?: string | null; moduleRel?: string; takeOver?: boolean; from?: string; now?: number }>): Promise<InstallResultV1>;
/** 🦀️ The native daemon command of this machine (`engine` file: `script`, `rust`, else `auto` behind the health gate), `undefined` when the script daemon runs. */
export function nativeEngineV1(entry: string, root: string, environment?: Readonly<Record<string, string | undefined>>): { readonly command: string; readonly args: readonly string[] } | undefined;
/** 🩺️ The health gate of the native daemon: fetches the binary when it is missing, self-checks it once per binary and records the pass in `native/gate.json`; resolves to whether the native daemon may run. */
export function gateNativeV1(entry: string, store: string | undefined, environment: Readonly<Record<string, string | undefined>>, limits: EntryLimitsV1, say?: (line: string) => void): Promise<boolean>;
export interface LogPolicyV1 { readonly maximumBytes: number; readonly keep: number; readonly intervalMilliseconds: number; readonly files: Readonly<Record<string, readonly string[]>>; }
/** 🪵️ The policy of the service log (size bound, kept copies, check interval, per-platform file). */
export const logPolicyV1: LogPolicyV1;
/** 🕰️ One log line with its UTC time. */
export function stampLineV1(now: number, line: string): string;
/** 🧵️ Cuts a byte stream into lines and writes each with its time. */
export function stampedWriterV1(write: (text: string) => void, now?: () => number): { push(chunk: string | Uint8Array): void; flush(): void };
/** ♻️ Cuts one log file by copy and truncate when it exceeds the policy; answers whether it cut. */
export function rotateLogV1(file: string, policy?: LogPolicyV1, io?: Record<string, (...args: any[]) => any>): boolean;
/** 🛡️ Starts the periodic cut of the service log of this platform. */
export function startLogRotationV1(policy?: LogPolicyV1, platform?: string, home?: string): ReturnType<typeof setInterval> | undefined;
