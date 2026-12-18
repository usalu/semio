/** 🎛️ Persisted local-only display preferences: language, colour theme, text size, the device (desktop or tablet, on a
 * window that is not a phone), whether others' cursors show, when
 * the others' answers show (never, once the learner submitted, or always), and whether the task icons move.
 *
 * The language is stored only once the learner chooses it; until then the browser's list preselects one of the offered
 * languages, and when it names none the client asks with {@link LanguageChoice}, which speaks every offered language at
 * once. The theme is the design system's surface appearance (system, light or dark) and the text size scales the root
 * font size, so every rem-based token of the design system grows with it. The pets of `../🐾️pets/🟦️.tsx` are off,
 * motionless, slightly active or lively, and lively until the learner chooses otherwise; the liveliness they had is remembered
 * while they are off, so the switch on every screen brings them back as they were. That the learner chose is a fact of
 * its own (`petsChosen`), because the preferences are stored as a whole on every change: only the pets' choice and the
 * pets' switch set it. A device that asks for reduced motion does not turn the pets or the icons down: both start as
 * vivid as they can, and what the learner then chooses holds. Whether calm and lively pets answer clicks and can be picked up (`petsPlay`) and whether
 * they may play with the page (`petsMischief`) are two more of the learner's yes-or-no, both yes until the learner says
 * no; under the pets' row the settings also play with the pets on stage without a pointer. The challenge the learner
 * chose last on a quiz's page is remembered per quiz as well — the next run of that quiz, from its page or its card,
 * starts at it, while a quiz never chosen on starts at medium, so an expert run on one quiz never makes another one
 * expert by a click — but it is chosen on that page, not in the settings.
 */

import { Fragment, useId, type ReactElement } from "react";
import { OverviewCard, SharedBorderRow, SharedBorderRowCell, ToggleGroup, type IconName } from "@semio-tech/ui-react/chrome";
import { isSlug, type Challenge, type Slug } from "@semio-tech/course";
import { COURSE_LOCALES, isCourseLocale, courseText, type CourseLabelKey, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { isChallenge, isRecord, type LocalStore } from "../💾️persistence/🟦️.ts";
import { BodyButton, CELL, CardIcon } from "../🪟️chrome/🟦️.tsx";
import { OTHERS_CHOICES, type OthersChoice } from "../🗳️crowd/🎛️preferences/🟦️.ts";
import { PET_CHOICES, type PetChoice, type PetLiveliness } from "../🐾️pets/🟦️.tsx";



/** 🌓️ A colour theme choice. */
export type ThemeChoice = "system" | "light" | "dark";

/** 🔠️ A text size choice. */
export type TextSize = "normal" | "large" | "larger" | "largest";

/** 📱️ Desktop or tablet, the two layouts a window that is not a phone can pin. */
export type CourseDevice = "desktop" | "tablet";


/** 🎨️ Every {@link ThemeChoice} with its label. */
export const THEME_CHOICES: readonly { readonly value: ThemeChoice; readonly label: CourseLabelKey; readonly icon: IconName }[] = [
  { value: "system", label: "course.preferences.themeSystem", icon: "monitor" },
  { value: "light", label: "course.preferences.themeLight", icon: "sun" },
  { value: "dark", label: "course.preferences.themeDark", icon: "moon" },
];

/** 🔡️ Every {@link TextSize} with its label and the factor it scales text by. */
export const TEXT_SIZES: readonly { readonly value: TextSize; readonly label: CourseLabelKey; readonly scale: number; readonly icon: IconName }[] = [
  { value: "normal", label: "course.preferences.textNormal", scale: 1, icon: "type" },
  { value: "large", label: "course.preferences.textLarge", scale: 1.125, icon: "type" },
  { value: "larger", label: "course.preferences.textLarger", scale: 1.25, icon: "typography" },
  { value: "largest", label: "course.preferences.textLargest", scale: 1.5, icon: "typography" },
];

/** 🗣️ The autonym of every {@link CourseLocale}, shown in its own language. */
export const LOCALE_NAMES: { readonly [L in CourseLocale]: CourseLabelKey } = { en: "course.preferences.english", de: "course.preferences.german" };

/** 🌐️ The icon of every {@link CourseLocale}: the same globe the language question already uses, beside the autonym. */
export const LOCALE_ICONS: { readonly [L in CourseLocale]: IconName } = { en: "globe", de: "globe" };





/** ⚙️ The display preferences of one device. */
export interface CoursePreferences {
  readonly locale?: CourseLocale;
  readonly theme: ThemeChoice;
  readonly textSize: TextSize;
  readonly device?: CourseDevice;
  readonly showCursors: boolean;
  readonly others: OthersChoice;
  readonly animateIcons: boolean;
  readonly iconsChosen: boolean;
  readonly pets: PetChoice;
  readonly petsLiveliness: PetLiveliness;
  readonly petsChosen: boolean;
  readonly petsPlay: boolean;
  readonly petsMischief: boolean;
  readonly challenges: { readonly [quiz: Slug]: Challenge };
}

/** 💾️ The stored preferences, falling back to the system theme, normal text, others' cursors shown, others' answers
 * once the learner submitted, animated icons and lively pets — both of which count as chosen only when the store says
 * so —, pets that answer clicks and can be picked up and that may play with the page (each on unless the store says
 * `false`; neither is a choice of liveliness, so neither marks one), and the challenge last chosen per quiz — only the
 * entries whose quiz is a slug and whose challenge is one of the four. */
export function readPreferences(store: LocalStore): CoursePreferences {
  const stored = store.read("preferences");
  const record = isRecord(stored) ? stored : {};
  const pets = PET_CHOICES.some((choice) => choice === record.pets) ? (record.pets as PetChoice) : "lively";
  return {
    locale: isCourseLocale(record.locale) ? record.locale : undefined,
    theme: THEME_CHOICES.some((choice) => choice.value === record.theme) ? (record.theme as ThemeChoice) : "system",
    textSize: TEXT_SIZES.some((size) => size.value === record.textSize) ? (record.textSize as TextSize) : "normal",
    ...(record.device === "desktop" || record.device === "tablet" ? { device: record.device } : {}),
    showCursors: record.showCursors !== false,
    others: OTHERS_CHOICES.some((choice) => choice === record.others) ? (record.others as OthersChoice) : "submitted",
    animateIcons: record.animateIcons !== false,
    iconsChosen: record.iconsChosen === true,
    pets,
    petsLiveliness: pets !== "off" ? pets : PET_CHOICES.some((choice) => choice !== "off" && choice === record.petsLiveliness) ? (record.petsLiveliness as PetLiveliness) : "lively",
    petsChosen: record.petsChosen === true,
    petsPlay: record.petsPlay !== false,
    petsMischief: record.petsMischief !== false,
    challenges: isRecord(record.challenges) ? Object.fromEntries(Object.entries(record.challenges).filter((entry): entry is [Slug, Challenge] => isSlug(entry[0]) && isChallenge(entry[1]))) : {},
  };
}

/** ⛰️ The challenge a run of `quiz` starts at: the one last chosen for it, medium until one is. */
export function challengeOf(preferences: CoursePreferences, quiz: Slug): Challenge {
  return Object.hasOwn(preferences.challenges, quiz) ? preferences.challenges[quiz]! : "medium";
}

/** 🧗️ The preferences with `challenge` chosen for `quiz`, every other quiz keeping its own. */
export function withChallenge(preferences: CoursePreferences, quiz: Slug, challenge: Challenge): CoursePreferences {
  return { ...preferences, challenges: { ...preferences.challenges, [quiz]: challenge } };
}

/** 🎞️ Whether the icons play their microanimations: what the learner chose, and until they choose, on — a device
 * that asks for reduced motion does not hold them still. */
export function effectiveIconMotion(animate: boolean, chosen: boolean): boolean {
  return chosen ? animate : true;
}

/** ✨️ The preferences with a choice the learner made for the icons: it is marked as chosen, so it holds whatever the
 * device asks for. */
export function withIcons(preferences: CoursePreferences, animate: boolean): CoursePreferences {
  return { ...preferences, animateIcons: animate, iconsChosen: true };
}

/** 🐕️ The preferences with a choice the learner made for the pets, in the preferences or with the switch on every
 * screen: it is marked as chosen, so it holds whatever the device asks for, and a choice that shows the pets is also
 * the liveliness they come back with after they were switched off. Nothing else marks a choice as chosen. */
export function withPets(preferences: CoursePreferences, pets: PetChoice): CoursePreferences {
  return { ...preferences, pets, petsLiveliness: pets === "off" ? preferences.petsLiveliness : pets, petsChosen: true };
}

/** 💽️ Stores the preferences. */
export function writePreferences(store: LocalStore, preferences: CoursePreferences): void {
  store.write("preferences", preferences);
}

/** 🔍️ The factor text is scaled by. */
export function textScale(size: TextSize): number {
  return TEXT_SIZES.find((entry) => entry.value === size)?.scale ?? 1;
}

/** 🔀️ The language switch: one pressed cell per language on one hairline, each a globe and its name in its own language, marked with its language. */
export function LanguageSwitch(props: { readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (locale: CourseLocale) => void }): ReactElement {
  const { locale, text, onChange } = props;
  return <ToggleGroup kind="single" semantics="radio" wrap className="course-setting-choice" aria-label={text("course.preferences.language")} items={COURSE_LOCALES.map((option) => ({ value: option, text: text(LOCALE_NAMES[option]), icon: LOCALE_ICONS[option], lang: option }))} value={locale} onValueChange={(chosen) => onChange(chosen as CourseLocale)} />;
}

/** 🌈️ One text in every offered language, each part marked with its language, joined by a middle dot. */
export function EveryLanguage(props: { readonly label: CourseLabelKey }): ReactElement {
  return (
    <>
      {COURSE_LOCALES.map((locale, index) => (
        <Fragment key={locale}>
          {index === 0 ? null : " · "}
          <span lang={locale}>{courseText(locale)(props.label)}</span>
        </Fragment>
      ))}
    </>
  );
}

/** 🧵️ The same text as {@link EveryLanguage} as one string, for where markup cannot go (the document title). */
export function everyLanguage(label: CourseLabelKey): string {
  return COURSE_LOCALES.map((locale) => courseText(locale)(label)).join(" · ");
}

/** 🌍️ The question no language is assumed for: which language? Asked in every offered language at once, in the order
 * they are offered, each invitation and each button in its own language and marked as such: one frame whose prominent title chip is the question and whose cells are a button and its invitation per language. */
export function LanguageChoice(props: { readonly onChoose: (locale: CourseLocale) => void }): ReactElement {
  const id = useId();
  return (
    <OverviewCard as="section" slot="course-language" headingId={id} headingLevel={1} focusableHeading chipSize="prominent" flush icon={<CardIcon icon="globe" />} title={<EveryLanguage label="course.preferences.language" />} className="course-language-list w-full flex-1" data={{ "data-card": "language", "data-layout": "page" }}>
      {COURSE_LOCALES.map((locale) => (
        <SharedBorderRow key={locale} lang={locale} framed={false} {...CELL} wrap className="course-language-item">
          <BodyButton icon="globe" onClick={() => props.onChoose(locale)}>{courseText(locale)(LOCALE_NAMES[locale])}</BodyButton>
          <SharedBorderRowCell className="flex-[2_1_14rem] px-double py-single"><span className="course-caption">{courseText(locale)("course.preferences.choose")}</span></SharedBorderRowCell>
        </SharedBorderRow>
      ))}
    </OverviewCard>
  );
}
