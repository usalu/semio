/** ⛰️ The challenge of a run in the client: its name, what it asks with the most points it gives, the chooser a quiz's
 * page offers before a run starts, and points at a challenge as text. The chooser is a group of real radios in the
 * identity step's pattern, each described by its line, so arrow keys move the choice and a screen reader says what each
 * one asks; it changes nothing but the choice, which the device remembers for the next run of every quiz.
 *
 * @see ../../../../🔨️modules/⛰️challenge/🟦️.ts — `CHALLENGE_RULES`, `points`
 * @see ../🪪️identity/🟦️.tsx — the fieldset pattern
 */

import { type ReactElement } from "react";
import { CHALLENGES, challengeRules, type Challenge } from "@semio-tech/course";
import type { CourseLocale, CourseText } from "../🌐️i18n/🟦️.ts";
import { formatPoints } from "../📏️quantity/🟦️.ts";
import { Icon, Radio, RadioGroup } from "@semio-tech/ui-react/chrome";

import { CHALLENGE_HINTS, CHALLENGE_ICONS, CHALLENGE_LABELS } from "./🏷️labels/🟦️.ts";
export { CHALLENGE_HINTS, CHALLENGE_ICONS, CHALLENGE_LABELS } from "./🏷️labels/🟦️.ts";

/** 💰️ `points` earned at `challenge` as text: its name and the points of its most, "Hard · Points: 261 of 300". */
export function challengeScored(challenge: Challenge, points: number, text: CourseText, locale: CourseLocale): string {
  return text("course.challenge.scored", { challenge: text(CHALLENGE_LABELS[challenge]), points: formatPoints(points, locale), par: formatPoints(challengeRules(challenge).par, locale) });
}

/** 🧗️ The challenge chooser of a quiz's page: four radio cards, each with its icon, what it asks and its most points. The
 * block's heading names the group (`labelledBy`); the chosen card is tinted and bordered, its radio is the real control. One card to a
 * row on a phone, two from 30rem of room and four in a row from 56rem. */
export function ChallengeChooser(props: { readonly challenge: Challenge; readonly labelledBy: string; readonly onChange: (challenge: Challenge) => void; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { challenge, onChange, text, locale } = props;
    return (
    <RadioGroup aria-labelledby={props.labelledBy} value={challenge} onValueChange={(value) => onChange(value as Challenge)} className="course-challenges" framed={false} wrap>
      {CHALLENGES.map((option) => (
        <Radio key={option} value={option} icon={<Icon icon={CHALLENGE_ICONS[option]} size={20} />} label={text(CHALLENGE_LABELS[option])} description={text(CHALLENGE_HINTS[option], { par: formatPoints(challengeRules(option).par, locale) })} />
      ))}
    </RadioGroup>
  );
}
