export type DependencyTreeStatusV1 = "ok" | "cold" | "damaged";
export type DependencyTreeLinkV1 = Readonly<{ link: string; target: string }>;
export type DependencyTreeScopeV1 = Readonly<{ directory: string; relative: string; root: boolean; targets: readonly DependencyTreeLinkV1[]; damaged: boolean }>;
export type DependencyTreeInspectionV1 = Readonly<{ status: DependencyTreeStatusV1; targets: readonly DependencyTreeLinkV1[]; foreign: readonly DependencyTreeLinkV1[]; packages: readonly Readonly<{ name: string; locked: string | undefined; installed: string | undefined; state: "ok" | "missing" | "version" | "unlocked" }>[]; scopes: readonly DependencyTreeScopeV1[] }>;
export type DependencyHealOptionsV1 = Readonly<{bootstrapRoot?:string; environment?: Readonly<Record<string, string | undefined>>; write?: (line: string) => void; signal?: AbortSignal; now?: () => number; run?: (command: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, write: (line: string) => void, signal: AbortSignal) => Promise<void> }>;
/** 🧯️ The closed contract of the dependency self-heal. */
export const dependencyHealContractV1: Readonly<Record<string, any>>;
/** 🔁️ Whether a missing package is one of the locked bootstrap packages. */
export function missingLockedBootstrapV1(root: string, message: string): boolean;
/** 📌️ Reads the exact locked bootstrap package plan without walking dependency scopes. */
export function lockedDependencyBootstrapPlanV1(root: string): readonly string[];
/** 👁️ Compares every managed dependency scope with reality. */
export function inspectDependencyTreeV1(root: string): DependencyTreeInspectionV1;
/** 📋️ The key packages one repair installs as `name@version`. */
export function dependencyHealPlanV1(seen: DependencyTreeInspectionV1): readonly string[];
/** 🔍️ Recognizes a missing package named by the checkout lock. */
export function missingLockedBootstrapV1(root: string, diagnostic: string): boolean;
/** 🩹️ Bootstraps the key packages of the front door before anything imports an installed package. */
export function healDependencyTreeV1(root: string, options?: DependencyHealOptionsV1): Promise<Readonly<{ status: "ok" | "cold" | "bypassed" | "peer" | "deferred" | "healed" | "ready"; packages?: readonly string[]; directory?: string }>>;
