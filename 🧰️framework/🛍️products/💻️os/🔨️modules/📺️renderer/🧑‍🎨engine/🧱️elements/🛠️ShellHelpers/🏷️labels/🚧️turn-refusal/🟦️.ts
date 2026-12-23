/** 🚧️ The shell's words for the stable codes of a step the guest stopped alone (`semio_framework_job::contained_fault`, `turn_verdict`). */

import notices from "./🔣️.json";

/** 🌐️ One notice per supported UI language. */
export type TurnRefusalNoticeV1 = Readonly<{ en: string; de: string }>;

/** 🔎️ The notice of `code`, or `undefined` when the code is not a turn refusal. */
export function turnRefusalNoticeV1(code: string | undefined): TurnRefusalNoticeV1 | undefined {
  return code !== undefined && Object.hasOwn(notices, code) ? (notices as Readonly<Record<string, TurnRefusalNoticeV1>>)[code] : undefined;
}
