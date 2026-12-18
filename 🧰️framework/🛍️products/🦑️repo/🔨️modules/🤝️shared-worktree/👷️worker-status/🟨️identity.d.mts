/** 🪪️ The identity record of `🧬️identity.json`. */
export type MachineIdentityV1 = Readonly<{
  version: 1; origin: string; name: string; platform: "macos" | "windows" | "linux";
  names: Readonly<{computer: string | null; local: string | null; host: string | null}>;
  interfaces: readonly Readonly<{name: string; mac: string | null; ipv4: readonly string[]; ipv6: readonly string[]}>[];
  hardware: Readonly<{model: string | null; chip: string | null; memoryBytes: number | null; diskBytes: number | null; serial: string | null}>;
  os: Readonly<{name: string | null; version: string | null}>;
  rustdeskId: string | null; atMs: number;
}>;
/** 🏃️ Runs a command and answers its trimmed output or `null`. */
export type CommandRunnerV1 = (command: string, args: readonly string[], timeoutMs?: number) => Promise<string | null>;
/** ⏱️ The rules of the identity record. */
export const identityPolicyV1: Readonly<{publishMs: number; staleMs: number; commandMs: number}>;
/** 🪪️ The fleet name `semio-<origin>`. */
export function identityFleetNameV1(origin: string): string;
/** 📂️ The path of the identity of an origin. */
export function identityPathV1(storeRoot: string, origin: string): string;
/** 🏃️ Runs one command with a timeout. */
export const runCommandV1: CommandRunnerV1;
/** 🖥️ The RustDesk ID or `null`. */
export function readRustdeskIdV1(input: Readonly<{platform: "macos" | "windows" | "linux"; run?: CommandRunnerV1; environment?: Readonly<Record<string, string | undefined>>}>): Promise<string | null>;
/** 🪪️ The identity of this machine. */
export function readIdentityV1(input: Readonly<{origin: string; platform?: "macos" | "windows" | "linux"; nowMs?: number; run?: CommandRunnerV1; file?: (path: string) => Promise<string | null>; environment?: Readonly<Record<string, string | undefined>>; interfaces?: Readonly<Record<string, readonly any[] | undefined>>; memoryBytes?: number; hostName?: string; cpuModel?: string; diskRoot?: string}>): Promise<MachineIdentityV1>;
/** 📣️ Publishes the identity atomically. */
export function publishIdentityV1(input: Readonly<{storeRoot: string; identity: MachineIdentityV1}>): Promise<string>;
/** 📚️ The published identities of a store by origin. */
export function readFleetIdentitiesV1(input: Readonly<{storeRoot: string}>): Promise<Readonly<Record<string, MachineIdentityV1>>>;
/** 🔁️ Publishes now and periodically. */
export function startIdentityPublisherV1(input: Readonly<{target: () => Readonly<{storeRoot?: string; origin?: string}> | undefined; signal?: AbortSignal; policy?: typeof identityPolicyV1; failed?: (error: unknown) => void; read?: (input: {origin: string}) => Promise<MachineIdentityV1>; publish?: (input: {storeRoot: string; identity: MachineIdentityV1}) => Promise<string>}>): Promise<void>;
