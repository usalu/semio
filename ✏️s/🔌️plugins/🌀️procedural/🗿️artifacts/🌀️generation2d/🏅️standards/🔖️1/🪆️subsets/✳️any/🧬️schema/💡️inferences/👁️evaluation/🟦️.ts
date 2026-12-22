/** 👁️ The evaluated program of a generation2d document: the outputs of every widget and the drawing layers that reach an output. */
export type Generation2dEvaluationInference = { evaluation: Record<string, unknown> | null; layers: Record<string, unknown>[] };
