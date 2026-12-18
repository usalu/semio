import type cases from "./🧬️idiom.cases.json";

export interface AuditResult {
  readonly radius: string[]; readonly radiusCount: number;
  readonly shadow: string[]; readonly shadowCount: number;
  readonly gap: string[]; readonly gapCount: number;
  readonly target: string[]; readonly targetCount: number;
  readonly scroll: string[]; readonly scrollCount: number;
  readonly overlay: string[]; readonly overlayCount: number;
  readonly contrast: string[]; readonly contrastCount: number;
  readonly cells: { i: number; x: number; y: number; w: number; h: number }[];
  readonly touch: boolean;
  readonly judged: number;
}

export function audit(cfg: typeof cases.geometry): AuditResult;
