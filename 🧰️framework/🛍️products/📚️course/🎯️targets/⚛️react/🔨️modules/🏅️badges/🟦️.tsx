/** 🏅️ Badges: the overview card with one tile per badge of the course (earned or still locked), the page behind it
 * listing every badge with its description and the day it was earned, and the badges earned in the runs of one quiz.
 * Earned and locked are told apart by an icon (a check or a lock) and in words, never by colour or opacity alone. The
 * tile's badges are cells of one shared-border row, the page's are the cards of one grid that tile edge to edge.
 *
 * @see https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html
 */

import { useId, type ReactElement } from "react";
import { CardGrid, CardGridCell, Icon, OverviewCard, Progress, SharedBorderRow, SharedBorderRowCell, overviewCardChipClass } from "@semio-tech/ui-react/chrome";
import { roomScope, type BadgeAward, type CourseBadgeView, type Slug } from "@semio-tech/course";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { formatDate } from "../📏️quantity/🟦️.ts";
import { CourseCard, Glyph, PageFrame, PageHeader, cn, type PaneView } from "../🪟️chrome/🟦️.tsx";
import { HOME_PAGES, type CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import { PanePeers } from "../👥️presence/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";

/** 🎗️ The award of `badge` the learner holds, if any. */
export function awardOf(state: CourseState, badge: Slug): BadgeAward | undefined {
  return state.learnerView?.badges.find((held) => held.badge === badge);
}

/** 🎯️ The badges of the course the learner earned in runs of `quiz`, in course order. */
export function badgesEarnedIn(state: CourseState, quiz: Slug): readonly CourseBadgeView[] {
  const runs = new Set((state.learnerView?.runs ?? []).filter((run) => run.quiz === quiz).map((run) => run.run));
  const earned = new Set((state.learnerView?.badges ?? []).filter((award) => runs.has(award.run)).map((award) => award.badge));
  return (state.course?.badges ?? []).filter((badge) => earned.has(badge.id));
}

/** ✅️ The mark of a badge's state for the eye: a check when earned, a lock when not. The glyph is a stroke on a
 * transparent ground. */
function BadgeMark(props: { readonly earned: boolean; readonly size?: "tiny" | "small"; readonly className?: string }): ReactElement {
  const icon = props.earned ? "check" : "lock";
  const size = props.size ?? "small";
  return (
    <span aria-hidden="true" data-badge-mark={icon} className={cn("inline-flex shrink-0 bg-transparent leading-none [&_svg]:size-full [&_svg]:bg-transparent [&_svg]:fill-none", size === "tiny" ? "size-tiny" : "size-small", props.className)}>
      <Icon icon={icon} size={size} />
    </span>
  );
}

/** 🎖️ The badges tile of the overview: one cell per badge on shared hairlines — its glyph with a check or a lock — and how many are earned; its title links to the badges page (`#badges`). */
export function BadgesCard(props: { readonly state: CourseState; readonly text: CourseText; readonly locale: CourseLocale; readonly revealed: boolean; readonly onOpen: () => void }): ReactElement {
  const { state, text, locale, revealed, onOpen } = props;
  const id = useId();
  const badges = state.course?.badges ?? [];
  const earned = badges.filter((badge) => awardOf(state, badge.id) !== undefined).length;
  return (
    <CourseCard
      id={id}
      card="badges"
      anchor={PRESENCE_ANCHORS.home("badges")}
      href={`#${HOME_PAGES.badges}`}
      onOpen={onOpen}
      revealed={revealed}
      icon="award"
      title={text("course.home.badges")}
      summary={text("course.home.badgesEarned", { earned, total: badges.length })}
    >
      <SharedBorderRow as="ul" wrap orientation="horizontal" framed={false} className="course-badge-strip">
        {badges.map((badge) => {
          const held = awardOf(state, badge.id) !== undefined;
          const standing = held ? text("course.home.earned") : text("course.home.locked");
          return (
            <SharedBorderRowCell as="li" key={badge.id} data-state={held ? "earned" : "locked"} title={`${localized(badge.label, locale)}: ${standing}`} className="course-badge-cell gap-single">
              <Glyph emoji={badge.emoji} />
              <BadgeMark earned={held} size="tiny" />
              <span className="sr-only">
                {localized(badge.label, locale)}: {standing}
              </span>
            </SharedBorderRowCell>
          );
        })}
      </SharedBorderRow>
    </CourseCard>
  );
}

/** 🥇️ The badges page behind the tile, one region named by its title: how many are earned as a progress cell, then a card for every badge in a grid whose cards share their edges — its glyph and name in the title chip, its requirement as the body and, in the footer chip, whether it is earned (with the day) or not yet. */
export function BadgesPage(props: { readonly state: CourseState; readonly text: CourseText; readonly locale: CourseLocale; readonly view: PaneView }): ReactElement {
  const { state, text, locale, view } = props;
  const id = useId();
  const badges = state.course?.badges ?? [];
  const earned = badges.filter((badge) => awardOf(state, badge.id) !== undefined).length;
  return (
    <PageFrame page={HOME_PAGES.badges} overlay={<PanePeers scope={state.course === undefined ? undefined : roomScope(state.course.id, { screen: "badges" })} opened={view.opened} />}>
      <section aria-labelledby={`${id}-title`} data-card="all-badges" data-presence-anchor={PRESENCE_ANCHORS.badges} className="course-badges">
        <PageHeader id={`${id}-title`} icon="award" title={text("course.home.badges")} caption={<span id={`${id}-count`}>{text("course.home.badgesEarned", { earned, total: badges.length })}</span>} />
        <SharedBorderRow framed orientation="horizontal" className="course-badges-progress">
          <Progress label={text("course.home.badgesEarned", { earned, total: badges.length })} value={earned} max={Math.max(1, badges.length)} valueText={`${earned} / ${badges.length}`} />
        </SharedBorderRow>
        <CardGrid as="ul" rows="auto" align="start" minColumn="var(--course-badge-min, 11rem)" role="list" className="course-badge-grid">
          {badges.map((badge) => {
            const award = awardOf(state, badge.id);
            const headingId = `${id}-${badge.id}`;
            return (
              <CardGridCell as="li" key={badge.id} data-state={award === undefined ? "locked" : "earned"}>
                <OverviewCard
                  as="section"
                  slot="badge"
                  headingId={headingId}
                  icon={<Glyph emoji={badge.emoji} />}
                  title={localized(badge.label, locale)}
                  footerLeft={
                    <span className={overviewCardChipClass}>
                      <BadgeMark earned={award !== undefined} size="tiny" />
                      {award === undefined ? text("course.home.locked") : text("course.badges.earnedOn", { date: formatDate(award.at, locale) })}
                    </span>
                  }
                >
                  <p className="course-badge-description">{localized(badge.description, locale)}</p>
                </OverviewCard>
              </CardGridCell>
            );
          })}
        </CardGrid>
      </section>
    </PageFrame>
  );
}
