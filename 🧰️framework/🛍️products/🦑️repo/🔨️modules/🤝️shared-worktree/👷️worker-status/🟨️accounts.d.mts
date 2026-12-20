/** 🆔️ The eight tools of `🧬️accounts.json#/$defs/id`. */
export type AccountToolIdV1 = "claude-desktop" | "claude-cli" | "codex-app" | "codex-cli" | "antigravity-app" | "antigravity-cli" | "cursor-app" | "cursor-cli";
/** 🖥️ The platforms of the record. */
export type AccountPlatformV1 = "macos" | "windows" | "linux";
/** 🔐️ One tool row of the record: never an email, a name or a token. */
export type AccountToolV1 = Readonly<{id: AccountToolIdV1; supported: boolean; installed: boolean; version: string | null; signedIn: boolean | null; plan: string | null; fingerprint: string | null}>;
/** 🔐️ The record of `🧬️accounts.json`. */
export type ToolAccountsV1 = Readonly<{version: 1; origin: string; platform: AccountPlatformV1; tools: readonly AccountToolV1[]; atMs: number}>;
/** 📇️ One catalog row. */
export type AccountCatalogRowV1 = Readonly<{id: AccountToolIdV1; kind: "app" | "cli"; provider: "anthropic" | "openai" | "google" | "cursor"; platforms: readonly AccountPlatformV1[]; name: string; login: Readonly<{en: string; de: string}>}>;
/** 🔌️ The replaceable local reads of the readers. */
export type AccountPortsV1 = Readonly<{
  platform?: AccountPlatformV1; nowMs?: number; salt?: string | null; environment?: Readonly<Record<string, string | undefined>>;
  run?: (command: string, args: readonly string[], timeoutMs?: number, environment?: Readonly<Record<string, string | undefined>>) => Promise<string | null>;
  file?: (path: string) => Promise<string | null>; exists?: (path: string) => boolean; list?: (directory: string) => readonly string[];
  sqlite?: (path: string, query: keyof typeof ACCOUNTS_QUERIES_V1, params?: readonly unknown[]) => Promise<readonly Record<string, unknown>[] | null>;
}>;
/** 🗺️ One row of the sign-in table. */
export type FleetLoginRowV1 = Readonly<{origin: string; platform: AccountPlatformV1; id: AccountToolIdV1; name: string; state: "unsupported" | "install" | "login" | "unknown" | "ok"; version: string | null; plan: string | null; fingerprint: string | null; login: Readonly<{en: string; de: string}>; stale: boolean; atMs: number}>;
/** 📇️ The catalog. */
export const accountsCatalogV1: readonly AccountCatalogRowV1[];
/** ⏱️ The policy. */
export const accountsPolicyV1: Readonly<{publishMs: number; staleMs: number; commandMs: number; salt: string}>;
/** 🗄️ The named read-only queries. */
export const ACCOUNTS_QUERIES_V1: Readonly<{"chromium-session": string; "cursor-account": string; "cursor-email": string}>;
/** 🫥️ Removes every email-like part of a text. */
export function redactAccountsV1(text: unknown): string;
/** 📂️ The path of the record of an origin. */
export function accountsPathV1(storeRoot: string, origin: string): string;
/** 🏃️ Runs one command with a timeout. */
export function runAccountsCommandV1(command: string, args: readonly string[], timeoutMs?: number, environment?: Readonly<Record<string, string | undefined>>): Promise<string | null>;
/** 🗄️ Answers the rows of one named query of a local SQLite file. */
export function querySqliteV1(path: string, name: keyof typeof ACCOUNTS_QUERIES_V1, params?: readonly unknown[]): Promise<readonly Record<string, unknown>[] | null>;
/** 🔏️ The fingerprint of an account. */
export function accountFingerprintV1(salt: string | null | undefined, provider: string, id: string | null | undefined): string | null;
/** 🔎️ Whether one tool exists for the platform and is installed. */
export function detectToolV1(input: AccountPortsV1 & Readonly<{id: AccountToolIdV1}>): Promise<Readonly<{id: AccountToolIdV1; supported: boolean; installed: boolean; version: string | null}>>;
/** 🔐️ The tool accounts of this machine. */
export function readAccountsV1(input: AccountPortsV1 & Readonly<{origin: string}>): Promise<ToolAccountsV1>;
/** 👁️ The email of one tool, live and never persisted. */
export function revealAccountV1(input: AccountPortsV1 & Readonly<{id: AccountToolIdV1}>): Promise<Readonly<{id: AccountToolIdV1; email: string | null}>>;
/** 🛡️ Refuses a record holding `@`. */
export function assertAccountsPrivateV1<T>(record: T): T;
/** 🧂️ The fleet salt, created once. */
export function readAccountsSaltV1(input: Readonly<{storeRoot: string}>): Promise<string | null>;
/** 📣️ Publishes the record atomically. */
export function publishAccountsV1(input: Readonly<{storeRoot: string; accounts: ToolAccountsV1}>): Promise<string>;
/** 📚️ The published records by origin. */
export function readFleetAccountsV1(input: Readonly<{storeRoot: string}>): Promise<Readonly<Record<string, ToolAccountsV1>>>;
/** 🔁️ Publishes now and periodically. */
export function startAccountsPublisherV1(input: Readonly<{target: () => Readonly<{storeRoot?: string; origin?: string}> | undefined; signal?: AbortSignal; policy?: typeof accountsPolicyV1; failed?: (error: unknown) => void; read?: (input: {origin: string; salt: string | null}) => Promise<ToolAccountsV1>; publish?: (input: {storeRoot: string; accounts: ToolAccountsV1}) => Promise<string>; salt?: (input: {storeRoot: string}) => Promise<string | null>}>): Promise<void>;
/** 🗺️ The sign-in rows of the fleet. */
export function fleetLoginsV1(fleet: Readonly<Record<string, ToolAccountsV1>>, options?: Readonly<{nowMs?: number; staleMs?: number}>): readonly FleetLoginRowV1[];
/** 📝️ The sign-in table as Markdown. */
export function fleetLoginsMarkdownV1(rows: readonly FleetLoginRowV1[], language: "en" | "de"): string;
