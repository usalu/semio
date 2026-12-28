import vocabulary from "./notice-vocabulary.json" with { type: "json" };
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import type { ContributionsPublishOutcome } from "./🟦️.ts";

/** 📣️ Reports only a current failed contribution delivery. */
export function contributionFailureNoticeV1(outcome: ContributionsPublishOutcome, current: boolean, locale: string, diagnostic?: { readonly code: string; readonly message: string } | null): { readonly text: string; readonly code: string } | null {
  if (outcome.status !== "failed" || !current) return null;
  const text = localizedLabelTextV1(vocabulary.labels, locale);
  return { text: diagnostic ? `${text} (${diagnostic.code}): ${diagnostic.message}` : text, code: vocabulary.code };
}
