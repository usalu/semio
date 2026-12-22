/** 📊️ The linear statics inference of a finite element document: every load case and combination, ordered by source identity. */
export type Six = [number, number, number, number, number, number];
export type Dof = "tx" | "ty" | "tz" | "rx" | "ry" | "rz";
export type ElementResult =
  | { kind: "bar"; n: number }
  | { kind: "beam"; stations: { x: number; n: number; v: number; m: number }[] }
  | { kind: "plane"; gauss: { sxx: number; syy: number; sxy: number; vonMises: number }[] }
  | { kind: "plate"; gauss: { mx: number; my: number; mxy: number }[] }
  | { kind: "solid"; gauss: { sxx: number; syy: number; szz: number; sxy: number; syz: number; sxz: number; vonMises: number }[] }
  | { kind: "shell"; gauss: { nxx: number; nyy: number; nxy: number; mxx: number; myy: number; mxy: number; vonMisesTop: number; vonMisesBottom: number }[] };
export type StaticCaseReport = {
  sourceId: string;
  displacements: { nodeId: string; values: Six }[];
  reactions: { nodeId: string; dof: Dof; value: number }[];
  elements: { elementId: string; result: ElementResult }[];
  residualNorm: number;
  reactionSum: Six;
};
export type FemStaticsInference = { cases: StaticCaseReport[] };
