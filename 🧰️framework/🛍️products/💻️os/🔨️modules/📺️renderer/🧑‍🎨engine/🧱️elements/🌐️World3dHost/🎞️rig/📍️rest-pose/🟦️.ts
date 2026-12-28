/** 📍️ Explain the static rig view and report unreadable rig data. */
import { readRigLane, rigProblemMessage } from "../🧬️lane/🟦️.ts";
import { rigLanguage } from "../🌐️labels/🟦️.ts";

export function worldRigRestPoseNoticeV1(rigJson: string, locale: string): string {
  const language = rigLanguage(locale);
  const notice = language === "de"
    ? "Die Ruhepose wird angezeigt. Animation, eingebettete Lichter und Kameras sind nicht aktiv."
    : "Showing the rest pose. Animation, embedded lights and cameras are not active.";
  const problem = readRigLane(rigJson).problems[0];
  return problem ? notice + " " + rigProblemMessage(problem.code, locale) : notice;
}
