/** 📈️ Every analysis of an architect program. */
export type AnalysisKind = "gap" | "conflict" | "dependency" | "capacity" | "demand" | "utilization" | "workflow" | "risk" | "cost" | "scenario" | "sensitivity" | "impact" | "trend" | "requirementComparison" | "requirementClustering" | "requirementFiltering" | "requirementSorting" | "requirementScoring" | "requirementWeighting" | "relationshipAnalysis";
export type ProgramDiagnostic = { severity: "info" | "warning" | "error"; code: string; message: string; entityId?: string; register?: string };
export type AnalysisResult = { kind: AnalysisKind; title: string; summary: string; findings: string[]; metrics: { name: string; value: number; unit: string | null }[]; diagnostics: ProgramDiagnostic[]; entityIds: string[] };
export type ProgramAnalysisInference = { analyses: AnalysisResult[] };
