/** 📊️ Checks the four published quality classes against the sparse cloud. */
export function pointQualityCounts(legend, sparse, kind) {
  const prefix = kind === "error" ? /^(?:Reprojection error|Rückprojektionsfehler):/u : /^(?:Pictures per point|Bilder je Punkt):/u;
  if (!prefix.test(legend)) throw new Error(`Missing ${kind} quality legend: ${legend}`);
  const counts = [...legend.matchAll(/\((\d+)\)/gu)].map(match => Number(match[1]));
  if (counts.length !== 4 || !Number.isSafeInteger(sparse) || sparse <= 0 || sparse > 1048576 || counts.reduce((a, b) => a + b, 0) !== sparse) throw new Error(`Quality bins ${counts} do not cover the published sparse count ${sparse}: ${legend}`);
  return counts;
}
