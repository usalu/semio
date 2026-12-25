/** 📋️ What the phone's more menu holds, loaded with the popover that shows it: the ways with the places they lead to, the introduction, the language and the legal pages.
 * @see ../../🟦️.tsx — the bar that opens it */
import type { ReactElement, ReactNode } from "react";
import { SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react/chrome";
import type { CourseLocale, CourseText } from "../../../🌐️i18n/🟦️.ts";
import { ExternalLink, legalLink, type CourseLegal } from "../../../⚖️legal/🟦️.tsx";
import { useReleaseClock } from "../../../🔓️access/🟦️.tsx";
import { WAY_ICONS, WAY_LABELS, navigationWays, placeName } from "../../../🚏️navigation/🟦️.tsx";
import type { CourseSession } from "../../../🧭️session/🟦️.ts";
import type { CourseState } from "../../../🧭️session/🧮️state/🟦️.ts";
import { BarCell } from "../../🔘️cells/🟦️.tsx";

/** 📋️ Back, forward and up as cells of a menu, each spelled out with the place it leads to, for a phone whose bar shows
 * arrows alone and no forward: only the ways that lead somewhere, and `onGone` after one was taken. */
export function NavigationMenu(props: { readonly session: CourseSession; readonly state: CourseState; readonly locale: CourseLocale; readonly text: CourseText; readonly onGone: () => void }): ReactElement {
  const { session, state, locale, text, onGone } = props;
  const at = useReleaseClock(state.course);
  const ways = navigationWays(state, at);
  const go = { back: () => session.back(), forward: () => session.forward(), up: () => session.up() };
  return (
    <>
      {(["back", "forward", "up"] as const).map((way) => {
        const target = ways[way];
        if (target === undefined) return null;
        const place = placeName(target, state, locale, text);
        return <BarCell key={way} data-course-way={way} icon={WAY_ICONS[way]} label={place === undefined ? text(WAY_LABELS[way].bare) : text(WAY_LABELS[way].to, { place })} word="always" className="course-popover-action" onClick={() => { go[way](); onGone(); }} />;
      })}
    </>
  );
}

/** 📋️ The items of the more menu; `language` is the language switch of the bar, `onGone` closes the menu. */
export function MoreItems(props: { readonly session: CourseSession; readonly state: CourseState; readonly legal?: CourseLegal; readonly locale: CourseLocale; readonly text: CourseText; readonly language: ReactNode; readonly onInfo: () => void; readonly onGone: () => void }): ReactElement {
  const { session, state, legal, locale, text, language, onInfo, onGone } = props;
  const links = [["course.legal.imprint", legalLink(legal?.imprint)], ["course.legal.policy", legalLink(legal?.privacy)]] as const;
  return (
    <>
      <NavigationMenu session={session} state={state} locale={locale} text={text} onGone={onGone} />
      <BarCell icon="info" label={text("course.introduction.replay")} word="always" className="course-popover-action" onClick={() => { onInfo(); onGone(); }} />
      <SharedBorderRowCell className="course-popover-title">{text("course.preferences.language")}</SharedBorderRowCell>
      <SharedBorderRow as="div" framed={false} role="group" aria-label={text("course.preferences.language")}>{language}</SharedBorderRow>
      {links.map(([key, href]) => href === undefined ? null : <ExternalLink key={key} href={href} external={text("course.legal.external")}>{text(key)}</ExternalLink>)}
    </>
  );
}
