/** 🏃️ The run of a procedure document: the final scope, one effect per executed step, and whether no step failed. */
export type ProcedureRunInference = { scope: Record<string, unknown>; effects: { stepId: string; kind: string; input: Record<string, unknown>; output?: Record<string, unknown>; error?: string }[]; succeeded: boolean };
