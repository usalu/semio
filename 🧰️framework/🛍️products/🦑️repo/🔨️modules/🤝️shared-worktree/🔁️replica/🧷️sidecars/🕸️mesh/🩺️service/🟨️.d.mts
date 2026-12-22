/** 🩺️ Declares the read-only gate verb `service` for its TypeScript consumers; the module itself stays a plain `.mjs` that runs without a build step. */
export type ServicePolicyV1 = Readonly<{
  launchd: Readonly<{ program: string; domain: string; labels: readonly string[]; missingStatus: number; timeoutMilliseconds: number }>;
  systemd: Readonly<{ program: string; units: readonly string[]; properties: readonly string[]; timeoutMilliseconds: number }>;
  codesign: Readonly<{ program: string; binaries: readonly Readonly<{ name: string; path: readonly string[] }>[]; timeoutMilliseconds: number }>;
  identifiers: readonly string[];
  tcc: Readonly<{ program: string; subsystem: string; window: string; maximumLines: number; timeoutMilliseconds: number }>;
  textCharacters: number;
  errorCharacters: number;
}>;
/** 🧯️ The typed failure of one fixed program. */
export type ServiceErrorV1 = Readonly<{ reason: "timeout" | "overflow" | "spawn" | "exit" | "no-user-manager"; exitCode: number | null; text: string }>;
/** 📟️ The fixed fields of one job or unit. */
export type ServiceFieldsV1 = Readonly<{ loaded: boolean | null; state: string | null; pid: number | null; lastExitCode: number | null; runs: number | null; program: string | null }>;
/** 🧾️ One job or unit of the record. */
export type ServiceUnitV1 = ServiceFieldsV1 & Readonly<{ label: string; error: ServiceErrorV1 | null }>;
/** 🔏️ The code signature of one binary. */
export type ServiceSignatureV1 = Readonly<{ identifier: string | null; team: string | null; adhoc: boolean; cdhash: string | null; class: "stable" | "certificate" | "cdhash" | "unsigned" | "unknown" }>;
/** 🗂️ One binary of the record. */
export type ServiceBinaryV1 = Readonly<{ name: string; present: boolean; kind: "file" | "directory" | "link" | "other" | null; mode: string | null; signature: ServiceSignatureV1 | null; error: ServiceErrorV1 | null }>;
/** 📑️ One TCC log entry. */
export type ServiceTccLineV1 = Readonly<{ at: string; type: string; process: string; pid: number; text: string }>;
/** 🧺️ The bounded TCC entries. */
export type ServiceTccLinesV1 = Readonly<{ lines: readonly ServiceTccLineV1[]; truncated: boolean }>;
/** 🩺️ The record of the gate verb `service` (`GateService` of the mesh schema). */
export type ServiceReportV1 = Readonly<{ version: 1; platform: "macos" | "linux" | "windows"; wallMs: number; units: readonly ServiceUnitV1[] | null; binaries: readonly ServiceBinaryV1[] | null; tcc: (ServiceTccLinesV1 & Readonly<{ predicate: string; window: string; error: ServiceErrorV1 | null }>) | null }>;
/** 🔌️ The result of one spawn, as `spawnSync` answers it. */
export type ServiceRunResultV1 = Readonly<{ status: number | null; stdout?: string | null; stderr?: string | null; error?: (Error & { code?: string }) | null }>;
/** 🚀️ The spawn helper the gate hands in. */
export type ServiceRunV1 = (program: string, args: string[], timeoutMilliseconds: number, environment?: NodeJS.ProcessEnv) => ServiceRunResultV1;
export function serviceLaunchdV1(text: string, policy: ServicePolicyV1): ServiceFieldsV1;
export function serviceSystemdV1(text: string, policy: ServicePolicyV1): ServiceFieldsV1;
export function serviceSignatureV1(text: string, policy: ServicePolicyV1): ServiceSignatureV1;
export function serviceTccPredicateV1(policy: ServicePolicyV1): string;
export function serviceTccLinesV1(text: string, policy: ServicePolicyV1): ServiceTccLinesV1;
export function serviceErrorV1(out: ServiceRunResultV1, policy: ServicePolicyV1): ServiceErrorV1 | null;
export function serviceReportV1(input: Readonly<{ platform: "macos" | "linux" | "windows"; policy: ServicePolicyV1; home: string; uid: number; nowMs: number; run: ServiceRunV1; environment: NodeJS.ProcessEnv | undefined; stat?: (path: string) => Readonly<{ mode: number; isFile(): boolean; isDirectory(): boolean; isSymbolicLink(): boolean }> }>): ServiceReportV1;
