export type Feature = { id: string; feature: string; action?: boolean; steps: string[]; gap?: string; excluded?: string };
export type Coverage = { id: string; feature: string; verdicts: number; failing: string[]; missing: string[]; gap?: string; excluded?: string; status: "passed" | "failed" | "unproven" | "excluded"; pass: boolean };
export function assessCoverage(features: Feature[], verdicts: { suite: string; step: string; pass: boolean }[]): Coverage[];
export type Verb = { id: string };
export function verbRoster(app: { readonly actions?: readonly Verb[]; readonly commands?: readonly Verb[]; readonly windowKinds?: readonly { readonly actions?: readonly Verb[] }[]; readonly modes?: readonly { readonly commands?: readonly Verb[] }[] }): string[];
export function auditInventory(verbs: string[], features: Feature[]): { complete: boolean; missing: string[]; stale: string[]; duplicate: string[] };
