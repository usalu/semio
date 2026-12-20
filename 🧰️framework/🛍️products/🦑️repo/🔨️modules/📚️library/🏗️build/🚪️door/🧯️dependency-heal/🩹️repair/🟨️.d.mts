import type { DependencyHealOptionsV1 } from "../🟨️.mjs";
/** 💬️ One message in the chosen language or in every offered language. */
export function dependencyHealTextV1(environment: Readonly<Record<string, string | undefined>>, key: string, values?: Readonly<Record<string, string | number | undefined>>): string;
/** 🔧️ The key package install arguments from the bun manager. */
export function dependencyHealArgumentsV1(environment: Readonly<Record<string, string | undefined>>, platform?: string): readonly string[];
/** 🏃️ Runs the install as an owned, cancellable child. */
export function runDependencyInstallV1(command: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, write: (line: string) => void, signal: AbortSignal): Promise<void>;
/** 🔎️ Returns the verified, unlocked bootstrap for the exact locked package plan. */
export function dependencyHealBootstrapV1(base: string, plan: readonly string[]): string | undefined;
/** 🧬️ Supplies the verified locked bootstrap to a candidate child. */
export function dependencyHealChildEnvironmentV1(root: string, environment: Readonly<Record<string, string | undefined>>): Readonly<Record<string, string | undefined>>;
/** 🩹️ Bootstraps the key packages into a private directory of the control area. */
export function repairDependencyTreeV1(root: string, options?: DependencyHealOptionsV1): Promise<Readonly<{ status: "peer" | "healed" | "ready"; packages: readonly string[]; directory?: string }>>;
/** 🧭️ Makes the key packages resolvable from the bootstrap directory for this process only. */
export function registerDependencyHealResolverV1(directory: string, names: readonly string[], runtime?: unknown): RegExp;
