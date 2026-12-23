/** ⚖️ Which unasked notice a merge report deserves. */
import type { Conflict, MergeReport, Severity } from "@semio-tech/framework";

export type MergeNoticeV1 = Readonly<{ labelKey: "ui.conflict.degraded" | "ui.conflict.replayFailed"; severity: Severity; flagged: Conflict | null }>;

/** 🔔️ A degraded merge already applied silently. A report that names no conflict but replayed with errors is a history
 * change below this human's later edits (a withdrawn refused edit), so those no longer apply. Quarantine has its badge. */
export function mergeNoticeV1(conflicts: readonly Conflict[] | null, report: MergeReport | null): MergeNoticeV1 | null {
  if (!report?.worst) return null;
  if (!report.conflict) return report.worst === "error" || report.worst === "fatal" ? { labelKey: "ui.conflict.replayFailed", severity: report.worst, flagged: null } : null;
  const flagged = (conflicts ?? []).find((conflict) => conflict.id === report.conflict);
  return flagged?.kind.kind === "degraded" ? { labelKey: "ui.conflict.degraded", severity: report.worst, flagged } : null;
}
