export type Feature = { id: string; feature: string; action?: boolean; steps: string[]; gap?: string; excluded?: string };
export type Coverage = { id: string; feature: string; verdicts: number; failing: string[]; missing: string[]; gap?: string; excluded?: string; status: "passed" | "failed" | "unproven" | "excluded"; pass: boolean };
export function assessCoverage(features: Feature[], verdicts: { suite: string; step: string; pass: boolean }[]): Coverage[];
export function auditInventory(actions: string[], features: Feature[]): { complete: boolean; missing: string[]; stale: string[]; duplicate: string[] };
