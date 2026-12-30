/** 📍️ Explain the static rig view and report unreadable rig data. */
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { readRigLane, rigProblemMessage } from "../🧬️lane/🟦️.ts";
import NOTICE from "./🔣️.json";

/** 📍️ Reports a static rig and any parsing fault; an absent lane has no notice. */
export function worldRigRestPoseNoticeV1(rigJson: string, locale: string): string;
export function worldRigRestPoseNoticeV1(rigJson: null | undefined, locale: string): null;
export function worldRigRestPoseNoticeV1(rigJson: string | null | undefined, locale: string): string | null;
export function worldRigRestPoseNoticeV1(rigJson: string | null | undefined, locale: string): string | null {
  if (rigJson == null) return null;
  const problem = readRigLane(rigJson).problems[0];
  const told = (language: keyof typeof NOTICE) => (problem ? `${NOTICE[language]} ${rigProblemMessage(problem.code, language)}` : NOTICE[language]);
  return localizedLabelTextV1({ en: told("en"), de: told("de") }, locale);
}
