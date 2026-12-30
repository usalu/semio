/** 📍️ Explain the static rig view and report unreadable rig data. */
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { readRigLane, rigProblemMessage } from "../🧬️lane/🟦️.ts";

const NOTICE = {
  en: "Showing the rest pose. Animation, embedded lights and cameras are not active.",
  de: "Die Ruhepose wird angezeigt. Animation, eingebettete Lichter und Kameras sind nicht aktiv.",
} as const;

export function worldRigRestPoseNoticeV1(rigJson: string, locale: string): string {
  const problem = readRigLane(rigJson).problems[0];
  const told = (language: keyof typeof NOTICE) => (problem ? `${NOTICE[language]} ${rigProblemMessage(problem.code, language)}` : NOTICE[language]);
  return localizedLabelTextV1({ en: told("en"), de: told("de") }, locale);
}
