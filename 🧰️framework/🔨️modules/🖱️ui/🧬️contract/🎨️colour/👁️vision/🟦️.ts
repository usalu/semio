/** 👁️ Linear RGB simulation shared with the native renderer in ./🦀️.rs. */
const matrices = {
  protan: [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
  deutan: [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]],
  tritan: [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.3039]],
  achroma: Array.from({ length: 3 }, () => [0.2126, 0.7152, 0.0722]),
};

export type Deficiency = keyof typeof matrices;

export function visionMatrix(deficiency: Deficiency, severity: number): number[][] {
  const t = Number.isFinite(severity) ? Math.min(1, Math.max(0, severity)) : 0;
  return matrices[deficiency].map((row, i) => row.map((value, j) => value * t + (i === j ? 1 - t : 0)));
}

/** 🎨️ Expand the three colour rows into SVG's four rows, preserving alpha. */
export function feColorMatrix(matrix: readonly (readonly number[])[]): number[] {
  return [...matrix.flatMap(row => [...row, 0, 0]), 0, 0, 0, 1, 0];
}
