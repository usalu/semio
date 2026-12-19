/** 🎚️ The settings page: language, theme, text size, the device, the pets and the others' answers as segmented choices. The page is a chunk of the home screen's own; the stored preferences it edits are read and written by {@link ../🟦️.tsx}, which the client needs before any screen.
 *
 * @see ../🟦️.tsx — the stored preferences
 */

import { useId, type ReactElement, type ReactNode } from "react";
import { Icon, OverviewCard, Radio, RadioGroup, SharedBorderRow, SharedBorderRowCell, Toggle, ToggleGroup, UI_MOBILE_MEDIA_QUERY, elementsSurfaceDeviceForLayout, useMediaQuery, type IconName } from "@semio-tech/ui-react/chrome";
import { COURSE_LOCALES, type CourseLabelKey, type CourseLocale, type CourseText } from "../../🌐️i18n/🟦️.ts";
import { CELL, CardIcon, CourseCard, Notice, PageFrame, useMeasuredDevice, type PaneView } from "../../🪟️chrome/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../../👥️presence/👁️view/🟦️.ts";
import { OTHERS_CHOICES, type OthersChoice } from "../../🗳️crowd/🎛️preferences/🟦️.ts";
import { PET_CHOICES, PetsPlay, effectivePetMode, usePetCast, usePetsForced, type PetChoice } from "../../🐾️pets/🟦️.tsx";
import { HOME_PAGES } from "../../🧭️session/🧮️state/🟦️.ts";
import { CourseDevice, THEME_CHOICES, TEXT_SIZES, CoursePreferences, effectiveIconMotion, withIcons, withPets, LOCALE_NAMES, LOCALE_ICONS } from "../🟦️.tsx";

/** 🔀️ The language switch: one pressed cell per language on one hairline, each a globe and its name in its own language, marked with its language. */
export function LanguageSwitch(props: { readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (locale: CourseLocale) => void }): ReactElement {
  const { locale, text, onChange } = props;
  return <ToggleGroup kind="single" semantics="radio" wrap className="course-setting-choice" aria-label={text("course.preferences.language")} items={COURSE_LOCALES.map((option) => ({ value: option, text: text(LOCALE_NAMES[option]), icon: LOCALE_ICONS[option], lang: option }))} value={locale} onValueChange={(chosen) => onChange(chosen as CourseLocale)} />;
}

/** 🖥️ Every {@link CourseDevice} with its label and icon. */
export const COURSE_DEVICES: readonly { readonly value: CourseDevice; readonly label: CourseLabelKey; readonly icon: IconName }[] = [
  { value: "desktop", label: "course.preferences.deviceDesktop", icon: "monitor" },
  { value: "tablet", label: "course.preferences.deviceTablet", icon: "tablet" },
];
/** 🐾️ The label of every {@link PetChoice}. */
export const PET_CHOICE_LABELS: { readonly [C in PetChoice]: CourseLabelKey } = { off: "course.preferences.petsOff", still: "course.preferences.petsStill", calm: "course.preferences.petsCalm", lively: "course.preferences.petsLively" };
/** 🐈️ The icon of every {@link PetChoice}. */
export const PET_CHOICE_ICONS: { readonly [C in PetChoice]: IconName } = { off: "eye-off", still: "pause", calm: "smile", lively: "sparkles" };
/** 👥️ The label of every {@link OthersChoice}. */
export const OTHERS_CHOICE_LABELS: { readonly [C in OthersChoice]: CourseLabelKey } = { never: "course.preferences.othersNever", submitted: "course.preferences.othersSubmitted", always: "course.preferences.othersAlways" };
/** 👤️ The icon of every {@link OthersChoice}. */
export const OTHERS_CHOICE_ICONS: { readonly [C in OthersChoice]: IconName } = { never: "eye-off", submitted: "check", always: "users" };
/** 🧱️ One group of the settings: a cell of the page's frame holding its own title row (the glyph and its h2) and its setting rows, all on the frame's one hairline. */
function SettingsGroup(props: { readonly icon: IconName; readonly title: string; readonly children: ReactNode }): ReactElement {
  const id = useId();
  return (
    <SharedBorderRow as="section" orientation="vertical" framed={false} {...CELL} aria-labelledby={id} className="course-group">
      <SharedBorderRowCell className="gap-double px-double py-single">
        <Icon icon={props.icon} size={20} className="shrink-0 text-muted-foreground" />
        <h2 id={id} className="m-0 text-[length:var(--course-section-size,1rem)] font-normal">{props.title}</h2>
      </SharedBorderRowCell>
      {props.children}
    </SharedBorderRow>
  );
}

/** 📏️ One setting: its label cell (with the description under it) and its control cells on one hairline, side by side from tablet width and the control under the label on a phone — the same fold in every group. */
function SettingRow(props: { readonly label: string; readonly labelId?: string; readonly description?: string; readonly descriptionId?: string; readonly children: ReactNode }): ReactElement {
  const phone = useMediaQuery(UI_MOBILE_MEDIA_QUERY);
  return (
    <SharedBorderRow framed={false} orientation="vertical" {...CELL}>
      <SharedBorderRow framed={false} {...CELL} orientation={phone ? "vertical" : "horizontal"}>
        <SharedBorderRowCell className="course-setting-label px-double py-single text-[length:var(--course-body-size,var(--text-base))]">
          <span id={props.labelId}>{props.label}</span>
        </SharedBorderRowCell>
        {props.children}
      </SharedBorderRow>
      {props.description === undefined ? null : (
        <SharedBorderRowCell className="px-double py-single">
          <span id={props.descriptionId} className="course-caption">{props.description}</span>
        </SharedBorderRowCell>
      )}
    </SharedBorderRow>
  );
}

/** 🔀️ A yes-or-no as a full-width `Toggle` cell: the label, the second line (the reason while it cannot be turned) and the word for its state. */
function SettingToggle(props: { readonly icon: IconName; readonly label: string; readonly description?: string; readonly checked: boolean; readonly disabled?: boolean; readonly text: CourseText; readonly data?: Readonly<Record<`data-${string}`, string>>; readonly onChange: (checked: boolean) => void }): ReactElement {
  const id = useId();
  return (
    <Toggle
      {...props.data}
      id={id}
      icon={props.icon}
      text={props.label}
      description={props.description}
      stateWord={{ on: props.text("course.preferences.on"), off: props.text("course.preferences.off") }}
      pressed={props.checked}
      disabled={props.disabled}
      onPressedChange={props.onChange}
      className="course-setting-toggle w-full"
    />
  );
}

/** 🍱️ A segmented choice as a `ToggleGroup`: one pressed cell per option on one hairline, the cells breaking into lines of the same row where they do not fit. */
function SettingChoice<T extends string>(props: { readonly label: string; readonly options: readonly { readonly value: T; readonly text: string; readonly icon: IconName; readonly lang?: string }[]; readonly value: T; readonly describedBy?: string; readonly onChange: (value: T) => void }): ReactElement {
  return <ToggleGroup kind="single" semantics="radio" wrap className="course-setting-choice" aria-label={props.label} aria-describedby={props.describedBy} items={props.options.map((option) => ({ value: option.value, text: option.text, icon: option.icon, lang: option.lang }))} value={props.value} onValueChange={(value) => props.onChange(value as T)} />;
}

/** 🎚️ The settings as four groups — appearance (language, theme, text size, the device), pets (their choice, whom
 * the learner meets, whether they answer clicks, may play with the page, and how to play with them), collaboration
 * (when the others' answers show as three radio cells, the others' cursors) and motion (the icons) — cells of one frame:
 * a choice is a label cell and its `ToggleGroup`, a yes-or-no a `Toggle` cell that says on or off, and a toggle that
 * cannot be turned says why in its second line. The pets' choice is the one stored, lively until the learner chooses
 * otherwise; under it the names of those on stage right now and, when the device forces its own colours, the notice that
 * this is why none show; the play with the pets on stage ({@link PetsPlay}) is drawn by the half of the pets' glue that
 * came with them. Icons move until the learner turns them off. */
export function PreferencesPanel(props: { readonly preferences: CoursePreferences; readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (preferences: CoursePreferences) => void }): ReactElement {
  const { preferences, locale, text, onChange } = props;
  const measured = useMeasuredDevice();
  const device = elementsSurfaceDeviceForLayout(measured, preferences.device);
  const cast = usePetCast();
  const pets = effectivePetMode(preferences.pets);
  const forced = usePetsForced() && pets !== "off";
  const resting = pets === "off" || pets === "still";
  const deviceId = useId();
  const scope = useId();
  const icons = effectiveIconMotion(preferences.animateIcons, preferences.iconsChosen);
  const othersHints: { readonly [C in OthersChoice]: CourseLabelKey } = { never: "course.preferences.othersNeverHint", submitted: "course.preferences.othersSubmittedHint", always: "course.preferences.othersAlwaysHint" };
  return (
    <>
      <SettingsGroup icon="settings" title={text("course.preferences.groupAppearance")}>
        <SettingRow label={text("course.preferences.language")}>
          <LanguageSwitch locale={locale} text={text} onChange={(chosen) => onChange({ ...preferences, locale: chosen })} />
        </SettingRow>
        <SettingRow label={text("course.preferences.theme")}>
          <SettingChoice label={text("course.preferences.theme")} options={THEME_CHOICES.map((choice) => ({ value: choice.value, text: text(choice.label), icon: choice.icon }))} value={preferences.theme} onChange={(theme) => onChange({ ...preferences, theme })} />
        </SettingRow>
        <SettingRow label={text("course.preferences.textSize")}>
          <SettingChoice label={text("course.preferences.textSize")} options={TEXT_SIZES.map((size) => ({ value: size.value, text: text(size.label), icon: size.icon }))} value={preferences.textSize} onChange={(textSize) => onChange({ ...preferences, textSize })} />
        </SettingRow>
        {device === "mobile" ? null : (
          <SettingRow label={text("course.preferences.device")} description={text("course.preferences.deviceHint")} descriptionId={deviceId}>
            <SettingChoice label={text("course.preferences.device")} describedBy={deviceId} options={COURSE_DEVICES.map((choice) => ({ value: choice.value, text: text(choice.label), icon: choice.icon }))} value={device} onChange={(chosen) => onChange({ ...preferences, device: chosen })} />
          </SettingRow>
        )}
      </SettingsGroup>
      <SettingsGroup icon="smile" title={text("course.preferences.groupPets")}>
        <SettingRow label={text("course.preferences.pets")}>
          <SettingChoice label={text("course.preferences.pets")} options={PET_CHOICES.map((choice) => ({ value: choice, text: text(PET_CHOICE_LABELS[choice]), icon: PET_CHOICE_ICONS[choice] }))} value={pets} onChange={(choice) => onChange(withPets(preferences, choice))} />
        </SettingRow>
        {forced ? <Notice cell tone="info">{text("course.preferences.petsForced")}</Notice> : null}
        {cast.length === 0 ? null : <SharedBorderRowCell className="px-double py-single"><p className="course-caption m-0">{text("course.preferences.petsCast", { names: cast.join(" · ") })}</p></SharedBorderRowCell>}
        <SettingToggle icon="smile" label={text("course.preferences.petsPlay")} description={resting ? text("course.preferences.petsResting") : undefined} text={text} data={{ "data-pets-allow": "play" }} checked={!resting && preferences.petsPlay} disabled={resting} onChange={(petsPlay) => onChange({ ...preferences, petsPlay })} />
        <PetsPlay text={text} row="course-pets-play" name="course-setting-label" />
      </SettingsGroup>
      <SettingsGroup icon="users" title={text("course.preferences.groupCollaboration")}>
        <SettingRow label={text("course.preferences.others")} labelId={`${scope}-others`}>
          <RadioGroup className="flex-auto" aria-labelledby={`${scope}-others`} name={`${scope}-others`} value={preferences.others} onValueChange={(others) => onChange({ ...preferences, others: others as OthersChoice })}>
            {OTHERS_CHOICES.map((choice) => (
              <Radio key={choice} className="flex-auto" value={choice} label={text(OTHERS_CHOICE_LABELS[choice])} description={text(othersHints[choice])} />
            ))}
          </RadioGroup>
        </SettingRow>
        <SettingToggle icon="users" label={text("course.preferences.cursors")} text={text} checked={preferences.showCursors} onChange={(showCursors) => onChange({ ...preferences, showCursors })} />
      </SettingsGroup>
      <SettingsGroup icon="sparkles" title={text("course.preferences.groupMotion")}>
        <SettingToggle icon="sparkles" label={text("course.preferences.motion")} text={text} checked={icons} onChange={(shown) => onChange(withIcons(preferences, shown))} />
      </SettingsGroup>
    </>
  );
}

/** 🧰️ The settings as one page frame: the page title as its prominent title chip (the page's `h1`), the caption that they apply to this device only as its first cell and the groups of {@link PreferencesPanel} as the cells after it. */
export function PreferencesPanelCard(props: { readonly preferences: CoursePreferences; readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (preferences: CoursePreferences) => void }): ReactElement {
  const id = useId();
  return (
    <OverviewCard as="section" slot="course-settings" headingId={id} headingLevel={1} focusableHeading chipSize="prominent" flush icon={<CardIcon icon="settings" />} title={props.text("course.preferences.title")} className="course-settings" data={{ "data-card": "preferences", "data-layout": "page" }}>
      <SharedBorderRowCell className="px-double py-single"><p className="course-caption m-0">{props.text("course.preferences.caption")}</p></SharedBorderRowCell>
      <PreferencesPanel {...props} />
    </OverviewCard>
  );
}

/** 🃏️ The preferences card of the overview: what can be set; its heading links to the page (`#prefs`). */
export function PreferencesCard(props: { readonly text: CourseText; readonly revealed: boolean; readonly onOpen: () => void }): ReactElement {
  const { text, revealed, onOpen } = props;
  const id = useId();
  return (
    <CourseCard
      id={id}
      card="preferences"
      anchor={PRESENCE_ANCHORS.home("preferences")}
      href={`#${HOME_PAGES.preferences}`}
      onOpen={onOpen}
      revealed={revealed}
      icon={<CardIcon icon="settings" />}
      title={text("course.preferences.title")}
      summary={text("course.preferences.summary")}
    />
  );
}

/** 📃️ The preferences page behind its card with shared cursor activity. */
export function PreferencesPage(props: { readonly course?: string; readonly preferences: CoursePreferences; readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (preferences: CoursePreferences) => void; readonly view: PaneView }): ReactElement {
  const { view, course, ...panel } = props;
  return (
    <PageFrame page={HOME_PAGES.preferences}>
      <PreferencesPanelCard {...panel} />
    </PageFrame>
  );
}
