
import type { Contributor } from "../👤️contributor/🟦️.ts";
import type { CommitBundleSection } from "../🧾️bundle-model/🟦️.ts";
import type { MetricsRunner } from "../📊️metrics/🏷️types/🟦️.ts";
import { gitRepoRoot } from "../🌳️git/🟦️.ts";
import { assignChangedPathsToBundles, buildBundlePathPrefixSets } from "../🧭️path-prefixes/🟦️.ts";
import { buildBundleDateDeltasMap, buildBundleDateSizeDeltasMap, formatBundleHeaderLine, partitionRangeDeltasByBundle, partitionRangeSizeDeltasByBundle, sortCommitBundlesByEditTotal, validateBundleCommitAttribution } from "../📈️attribution/🟦️.ts";
import { createDefaultMetricsRunner } from "../📊️metrics/💾️scan/🟦️.ts";
import { buildCommitMetricsForRange, countBytesUnderPathPrefixes, countUnifiedLocUnderPathPrefixes, formatCommitMetricsLines } from "../📊️metrics/🧮️summary/🟦️.ts";
import { formatBundleSubject } from "../🔖️tags/🟦️.ts";
import { formatBundleDateLine } from "../📅️dates/🟦️.ts";

export function buildCommitMessage(root: string, contributor: Contributor, bundles: CommitBundleSection[], wipSha: string, head = "HEAD", metricsRunner?: MetricsRunner, now = new Date()): string {
  root = gitRepoRoot(root);
  const pathAssignments = assignChangedPathsToBundles(root, wipSha, head, bundles);
  const sorted = sortCommitBundlesByEditTotal(root, wipSha, head, bundles, pathAssignments);
  bundles = sorted.bundles;
  const runner = metricsRunner ?? createDefaultMetricsRunner();
  validateBundleCommitAttribution(root, wipSha, head, bundles, runner);
  const prefixSets = buildBundlePathPrefixSets(root, wipSha, head, bundles);
  const { bundleTotals: ulocBundleTotals } = partitionRangeDeltasByBundle(root, wipSha, head, bundles, prefixSets);
  const { bundleTotals: sizeBundleTotals } = partitionRangeSizeDeltasByBundle(root, wipSha, head, bundles, prefixSets);
  const dateDeltas = buildBundleDateDeltasMap(root, wipSha, head, bundles);
  const dateSizeDeltas = buildBundleDateSizeDeltasMap(root, wipSha, head, bundles);
  const ulocBundleBlocs = prefixSets.map((prefixes) => countUnifiedLocUnderPathPrefixes(root, prefixes));
  const sizeBundleBlocs = prefixSets.map((prefixes) => countBytesUnderPathPrefixes(root, prefixes));
  const lines: string[] = [formatBundleSubject(contributor, now), ""];
  for (let bi = 0; bi < bundles.length; bi++) {
    const bundle = bundles[bi]!;
    const ulocBloc = ulocBundleBlocs[bi] ?? 0;
    const sizeBloc = sizeBundleBlocs[bi] ?? 0;
    lines.push(formatBundleHeaderLine(bundle.label, ulocBundleTotals[bi] ?? { added: 0, removed: 0, edited: 0 }, sizeBundleTotals[bi] ?? { added: 0, removed: 0, edited: 0 }, ulocBloc, sizeBloc));
    const perDay = dateDeltas.get(bi);
    const perSizeDay = dateSizeDeltas.get(bi);
    for (const section of bundle.dates) {
      const dayUloc = perDay?.get(section.dateLine) ?? { added: 0, removed: 0, edited: 0 };
      const daySize = perSizeDay?.get(section.dateLine) ?? { added: 0, removed: 0, edited: 0 };
      lines.push(formatBundleDateLine(section.dateLine, dayUloc, daySize, ulocBloc, sizeBloc));
      lines.push(...section.bullets);
    }
    if (bi < bundles.length - 1) lines.push("");
  }
  const metrics = formatCommitMetricsLines(buildCommitMetricsForRange(root, wipSha, head, undefined, runner));
  if (metrics.length > 0) lines.push(...metrics, "");
  lines.push(`Signed-off-by: ${contributor.name} <${contributor.email}>`);
  return `${lines.join("\n")}\n`;
}
