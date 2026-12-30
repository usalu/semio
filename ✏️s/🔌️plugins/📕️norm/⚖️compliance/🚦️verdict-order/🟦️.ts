/** 🚦️ The verdict order of compliance checks, TypeScript twin of `CheckStatus::severity` and `governing_check`. */
import order from "./🧬️schema/🔣️.json";

export type VerdictStatus = "fail" | "warning" | "unverifiedBasis" | "pass" | "info" | "notApplicable";
export type Verdict = { status: VerdictStatus; utilisation: number | null };

export const verdictOrder = order.enum as readonly VerdictStatus[];

/** 🚦️ The rank of a status: the higher, the more severe; an unknown status is an error. */
export function severity(status: VerdictStatus): number {
  const index = verdictOrder.indexOf(status);
  if (index < 0) throw new Error(`unknown check status ${status}`);
  return verdictOrder.length - 1 - index;
}

/** 👑️ The item that stands for the group: most severe status, then highest utilisation, then the first. */
export function governing<T>(items: readonly T[], verdict: (item: T) => Verdict): T | undefined {
  return items.reduce<T | undefined>((best, item) => {
    if (best === undefined) return item;
    const [a, b] = [verdict(item), verdict(best)];
    return (severity(a.status) - severity(b.status) || (a.utilisation ?? -1) - (b.utilisation ?? -1)) > 0 ? item : best;
  }, undefined);
}

/** 📶️ The utilisation a group reports: that of the governing item among those with a ratio, null when none has one. */
export function reportedUtilisation<T>(items: readonly T[], verdict: (item: T) => Verdict): number | null {
  const best = governing(items.filter((item) => verdict(item).utilisation !== null), verdict);
  return best === undefined ? null : verdict(best).utilisation;
}
