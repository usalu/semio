/** 🏫️ The learner on home: the sign-in tile with the three ways to appear as radio rows, or — signed in — the tile with the totals, who else is online and the way to the profile; and the profile page behind it — avatar, name and totals, the best result of every quiz played with the way back into an open run, every run with its status, challenge, score, points and dates, and the badges earned with their days. Both are pure views over session state; the
 * profile shares its public presentation and presence cursors. Switching identity or signing out always asks first: an anonymous learner
 * gives up the only key to the progress and has to say so, a pseudonymous or named one is told how to come back.
 *
 * @see ../🏠️home/🟦️.tsx — the overview the card sits on and the pane the page fills
 * @see https://www.w3.org/WAI/WCAG22/Understanding/error-prevention-legal-financial-data.html — confirm what cannot be undone
 */

import { clientAccess, useReleaseClock } from "../🔓️access/🟦️.tsx";
import { useId, useState, type ReactElement } from "react";
import { challengeRules, learnerTag, roomScope, type Identity, type RunSummary } from "@semio-tech/course";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { CHALLENGE_LABELS } from "../⛰️challenge/🏷️labels/🟦️.ts";
import { formatDate, formatInstant, formatPoints, formatScore } from "../📏️quantity/🟦️.ts";
import { identityDraft, learnerName } from "../🪪️identity/🟦️.tsx";
import { IDENTITY_KINDS, IdentityChoices, IdentityPublicNotice } from "../🪪️identity/🧾️screen/🟦️.tsx";
import { awardOf } from "../🏅️badges/🟦️.tsx";
import { ownRow } from "../🏆️leaderboard/🟦️.tsx";
import type { Act } from "../📖️quiz-page/🟦️.tsx";
import { BodyButton, CardIcon, CourseCard, Dialog, Facts, Glyph, Missing, PageFrame, PageHeader, Records, ROW, TABLE, cn, type PaneView } from "../🪟️chrome/🟦️.tsx";
import { Badge, Icon, OverviewCardAction, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react/chrome";
import { OnlineMark, PanePeers, PresenceList, paintStyle, usePresenceView } from "../👥️presence/🟦️.tsx";
import { usePresenceFollow } from "../👀️follow/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { HOME_PAGES, overallLeaderboard, type CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import { type CourseSession } from "../🧭️session/🟦️.ts";

interface LearnerProps {
  readonly session: CourseSession;
  readonly state: CourseState;
  readonly text: CourseText;
  readonly locale: CourseLocale;
}

function totals(props: LearnerProps, publicTag?: string): { readonly name: string; readonly points: string; readonly facts: readonly string[] } | undefined {
  const { state, text, locale } = props;
  const { learner, learnerView, course } = state;
  const leaderboard = overallLeaderboard(state);
  if (learner === undefined || course === undefined) return undefined;
  const tag = publicTag ?? learnerTag(learner.id);
  const played = course.quizzes.filter((quiz) => learnerView?.best[quiz.id] !== undefined).length;
  const earned = course.badges.filter((badge) => awardOf(state, badge.id) !== undefined).length;
  const row = leaderboard === undefined ? undefined : ownRow(leaderboard.board, tag);
  return {
    name: learnerName(learner.identity, tag, text),
    points: text("course.home.points", { points: formatPoints(learnerView?.total ?? 0, locale) }),
    facts: [
      text("course.home.played", { played, total: course.quizzes.length }),
      text("course.home.badgesEarned", { earned, total: course.badges.length }),
      ...(row === undefined || leaderboard === undefined ? [] : [text("course.home.rank", { rank: row.rank, total: leaderboard.board.learners })]),
    ],
  };
}

/** 🔤️ The capital letters a name is abbreviated to: the first letters of its first two words (a trailing `#tag` is no word), the first letter of a single word. */
export function initialsOf(name: string): string {
  const words = name.replace(/#\S+/gu, "").split(/\s+/u).filter((word) => word !== "");
  return words.slice(0, 2).map((word) => [...word][0]!).join("").toUpperCase();
}

/** 🧑‍🎓️ The avatar plate: the learner's initials on the palette colour of their place in the room, the same colour others see them with. */
export function Avatar(props: { readonly name: string }): ReactElement {
  const { me, colours } = usePresenceView();
  const colour = me === undefined ? 0 : (colours.get(me) ?? 0);
  return <span aria-hidden="true" data-slot="avatar" className="course-avatar" style={paintStyle(colour)}>{initialsOf(props.name)}</span>;
}

/** 🟢️ The learner's own online mark, in their palette colour, with its word. */
function Online(props: { readonly text: CourseText }): ReactElement {
  const { me, colours } = usePresenceView();
  return <><OnlineMark colour={me === undefined ? 0 : (colours.get(me) ?? 0)} text={props.text} />{props.text("course.learner.online")}</>;
}

/** 🔁️ "Switch identity" or "Sign out" and the question each opens: what leaving this identity means for this learner, the safe answer focused. Switching continues in the identity dialog; signing out returns to the overview. */
export function SwitchIdentity(props: Pick<LearnerProps, "session" | "state" | "text"> & { readonly mode?: "switch" | "signOut" }): ReactElement | null {
  const { session, state, text } = props;
  const signOut = props.mode === "signOut";
  const id = useId();
  const [asking, setAsking] = useState(false);
  const learner = state.learner;
  const publicTag = usePresenceFollow().following;
  if (learner === undefined) return null;
  const anonymous = learner.identity === undefined || learner.identity.kind === "anonymous";
  const name = learnerName(learner.identity, publicTag ?? learnerTag(learner.id), text);
  const close = (): void => setAsking(false);
  return (
    <>
      <BodyButton icon={signOut ? "x" : "user"} variant={signOut ? "danger" : "secondary"} onClick={() => setAsking(true)}>{text(signOut ? "course.identity.signOut" : "course.identity.switch")}</BodyButton>
      {asking ? (
        <Dialog
          id={`${id}-title`}
          role="alertdialog"
          icon={<CardIcon icon="user" />}
          title={text(signOut ? "course.identity.signOutTitle" : "course.identity.switchTitle")}
          describedBy={`${id}-body`}
          onEscape={close}
          footerLeft={
            <OverviewCardAction data-autofocus="" onClick={close}><Icon icon="x" size="small" />
       {text(signOut ? "course.identity.signOutKeep" : "course.identity.switchKeep")}
      </OverviewCardAction>
          }
          footerRight={
            <OverviewCardAction primary onClick={() => {
        close();
        session.forgetLearner();
        if (signOut) session.open({ screen: "home" }, true);
       }}>
       {text(anonymous ? (signOut ? "course.identity.signOutLose" : "course.identity.switchLose") : signOut ? "course.identity.signOut" : "course.identity.switch")}
      </OverviewCardAction>
          }
        >
          <p id={`${id}-body`} className="m-0 text-sm leading-normal">
            {text(anonymous ? "course.identity.switchAnonymous" : "course.identity.switchNamed", { name })}
          </p>
        </Dialog>
      ) : null}
    </>
  );
}

/** 🔘️ The three ways to appear as radio rows and the primary "Continue" that opens the identity dialog at the step after the choice; the recommended pseudonym is chosen at first. Shared by the home tile and the page of a signed-out learner. */
export function SignInChoices(props: Pick<LearnerProps, "session" | "text"> & { readonly notice?: boolean; readonly framed?: boolean }): ReactElement {
  const { session, text } = props;
  const scope = useId();
  const [kind, setKind] = useState<Identity["kind"]>(IDENTITY_KINDS.find((option) => option.recommended)?.kind ?? "anonymous");
  return (
    <SharedBorderRow framed={props.framed === true} orientation="vertical" data-slot="sign-in-choices">
      <IdentityChoices scope={scope} kind={kind} text={text} onChange={setKind} />
      {props.notice === true ? <IdentityPublicNotice text={text} /> : null}
      <SharedBorderRowCell className="justify-end p-0">
        <BodyButton icon="chevron-right" primary onClick={() => { identityDraft.set(kind); session.open({ screen: "identity" }); }}>{text("course.identity.submit")}</BodyButton>
      </SharedBorderRowCell>
    </SharedBorderRow>
  );
}

/** 🃏️ The learner's card on the overview: the way to sign in, or the learner's name with the totals; its heading opens the profile (`#learner`). */
export function LearnerCard(props: LearnerProps & { readonly revealed: boolean; readonly onOpen: () => void }): ReactElement | null {
  const { session, state, text, locale, revealed, onOpen } = props;
  const id = useId();
  const shown = totals(props, usePresenceFollow().following);
  if (state.course === undefined) return null;
  if (shown === undefined) return <CourseCard id={id} card="learner" anchor={PRESENCE_ANCHORS.home("learner")} revealed={revealed} icon={<CardIcon icon="user" />} title={text("course.identity.signIn")} preview={<SignInChoices session={session} text={text} />} />;
  return (
    <CourseCard
      id={id}
      card="learner"
      anchor={PRESENCE_ANCHORS.home("learner")}
      href={`#${HOME_PAGES.learner}`}
      onOpen={onOpen}
      revealed={revealed}
      icon={<Avatar name={shown.name} />}
      title={shown.name}
      status={<Online text={text} />}
      summary={shown.points}
      preview={<><Facts items={shown.facts} /><PresenceList course={state.course} text={text} locale={locale} /></>}
    />
  );
}

const STATUS = { open: "course.learner.statusOpen", submitted: "course.learner.statusSubmitted", voided: "course.learner.statusVoided" } as const;

function RunRow(props: LearnerProps & { readonly run: RunSummary; readonly busy: boolean; readonly act: Act; readonly at: number }): ReactElement {
  const { session, state, text, locale, run, busy, act } = props;
  const quiz = state.course?.quizzes.find((candidate) => candidate.id === run.quiz);
  const available = clientAccess(state.course, run.quiz, props.at);
  const cell = "border-b border-normal px-single py-single text-left align-top";
  return (
    <tr {...TABLE.row}>
      <th {...TABLE.name} data-cell="name" className={cn(cell, "course-name font-normal")}>
        {quiz === undefined ? run.quiz : localized(quiz.title, locale)}
      </th>
      <td {...TABLE.cell} data-label={text("course.learner.status")} className={cn(cell, "course-nowrap")}>
        {text(STATUS[run.status])}
      </td>
      <td {...TABLE.cell} data-label={text("course.learner.challenge")} className={cn(cell, "course-nowrap")}>
        {text(CHALLENGE_LABELS[run.challenge])}
      </td>
      <td {...TABLE.cell} data-label={text("course.learner.score")} className={cn(cell, "course-nowrap tabular-nums")}>
        {run.score === undefined ? <Missing label={text("course.learner.noScore")} /> : formatScore(run.score, locale)}
      </td>
      <td {...TABLE.cell} data-label={text("course.learner.points")} className={cn(cell, "course-nowrap tabular-nums")}>
        {run.points === undefined ? <Missing label={text("course.learner.noPoints")} /> : text("course.learner.pointsOf", { points: formatPoints(run.points, locale), par: formatPoints(challengeRules(run.challenge).par, locale) })}
      </td>
      <td {...TABLE.cell} data-label={text("course.learner.started")} className={cn(cell, "course-nowrap tabular-nums")}>
        {formatInstant(run.startedAt, locale)}
      </td>
      <td {...TABLE.cell} data-label={text("course.learner.submitted")} className={cn(cell, "course-nowrap tabular-nums")}>
        {run.submittedAt === undefined ? <Missing label={text("course.learner.notSubmitted")} /> : formatInstant(run.submittedAt, locale)}
      </td>
      <td {...TABLE.cell} data-cell="lead" className={cn(cell, "course-nowrap")}>
        {run.status === "submitted" ? (
          <BodyButton icon="bar-chart-3" disabled={!available} onClick={() => session.open({ screen: "results", run: run.run })}>{text("course.learner.viewResult")}</BodyButton>
        ) : run.status === "open" ? (
          <BodyButton icon="play" primary disabled={busy || !available} onClick={() => act((signal) => session.resumeRun(run.run, signal))}>
      {text("course.home.resume", { challenge: text(CHALLENGE_LABELS[run.challenge]) })}
     </BodyButton>
        ) : null}
      </td>
    </tr>
  );
}


/** 🥇️ The run that counts for a quiz: the submitted run with the most points. */
function bestRunOf(runs: readonly RunSummary[], quiz: string): RunSummary | undefined {
  return runs.filter((run) => run.quiz === quiz && run.status === "submitted").reduce<RunSummary | undefined>((best, run) => (best === undefined || (run.points ?? 0) > (best.points ?? 0) ? run : best), undefined);
}

/** 🏁️ A row per quiz the learner has played or opened: its title, the best result, and the way on — back into the open run or to the result of the best one. */
function ResultRows(props: LearnerProps & { readonly runs: readonly RunSummary[]; readonly busy: boolean; readonly act: Act; readonly at: number }): ReactElement | null {
  const { session, state, text, locale, runs, busy, act } = props;
  const rows = (state.course?.quizzes ?? []).flatMap((quiz) => {
    const best = state.learnerView?.best[quiz.id];
    const open = runs.find((run) => run.quiz === quiz.id && run.status === "open");
    return best === undefined && open === undefined ? [] : [{ quiz, best, open, finished: bestRunOf(runs, quiz.id) }];
  });
  if (rows.length === 0) return null;
  return (
    <SharedBorderRow as="ul" framed={false} orientation="vertical" {...ROW} data-slot="profile-results">
      {rows.map(({ quiz, best, open, finished }) => {
        const available = clientAccess(state.course, quiz.id, props.at);
        return (
          <SharedBorderRow as="li" framed={false} {...ROW} key={quiz.id} data-quiz={quiz.id} wrap>
            <SharedBorderRowCell className="min-w-[10rem] flex-1 flex-col items-start justify-center">
              <span className="course-profile-result-title">{localized(quiz.title, locale)}</span>
              <span className="course-profile-result-best">{best === undefined ? text("course.learner.statusOpen") : text("course.quiz.best", { percent: Math.round(best.score * 100), challenge: text(CHALLENGE_LABELS[best.challenge]) })}</span>
            </SharedBorderRowCell>
            {open !== undefined ? (
              <BodyButton icon="play" primary disabled={busy || !available} onClick={() => act((signal) => session.resumeRun(open.run, signal))}>{text("course.home.resume", { challenge: text(CHALLENGE_LABELS[open.challenge]) })}</BodyButton>
            ) : finished === undefined ? null : (
              <BodyButton icon="bar-chart-3" disabled={!available} onClick={() => session.open({ screen: "results", run: finished.run })}>{text("course.learner.viewResult")}</BodyButton>
            )}
          </SharedBorderRow>
        );
      })}
    </SharedBorderRow>
  );
}

/** 📇️ The learner's profile page behind the card: who they appear as and their totals, the best results and the runs newest first, the badges earned, and the way out. A learner who is not signed in sees the three ways to appear instead. */
export function LearnerPage(props: LearnerProps & { readonly view: PaneView; readonly busy: boolean; readonly act: Act }): ReactElement | null {
  const { state, text, locale } = props;
  const at = useReleaseClock(state.course);
  const id = useId();
  const shown = totals(props, usePresenceFollow().following);
  if (shown === undefined) {
    return (
      <PageFrame page={HOME_PAGES.learner}>
        <section data-card="learner" data-layout="page" aria-labelledby={`${id}-head`} className="course-card-page course-signin-page">
          <PageHeader id={`${id}-head`} icon="user" title={text("course.identity.signIn")} caption={text("course.identity.lead")} focusable />
          <div className="course-profile-frame">
            <SignInChoices session={props.session} text={text} notice framed />
          </div>
        </section>
      </PageFrame>
    );
  }
  const runs = [...(state.learnerView?.runs ?? [])].sort((left, right) => right.startedAt - left.startedAt);
  const held = (state.course?.badges ?? []).flatMap((badge) => {
    const award = awardOf(state, badge.id);
    return award === undefined ? [] : [{ badge, award }];
  });
  const kind = state.learner?.identity?.kind ?? "anonymous";
  const head = "border-b border-normal px-single py-single text-left font-semibold course-nowrap";
  const columns = ["course.learner.quiz", "course.learner.status", "course.learner.challenge", "course.learner.score", "course.learner.points", "course.learner.started", "course.learner.submitted"] as const;
  const results = <ResultRows {...props} runs={runs} at={at} />;
  const section = (key: string, title: string): ReactElement => <SharedBorderRowCell><h2 id={`${id}-${key}`} className="course-profile-heading">{title}</h2></SharedBorderRowCell>;
  return (
    <PageFrame page={HOME_PAGES.learner} overlay={<PanePeers scope={state.course === undefined ? undefined : roomScope(state.course.id, { screen: "learner" })} opened={props.view.opened} />}>
      <section data-card="profile" data-layout="page" aria-labelledby={`${id}-head`} className="course-card-page course-profile">
        <PageHeader id={`${id}-head`} icon={<Avatar name={shown.name} />} title={shown.name} caption={shown.points} focusable />
        <SharedBorderRow orientation="vertical" data-slot="profile-frame" className="course-profile-frame">
          {section("profile", text("course.learner.profile"))}
          <SharedBorderRow framed={false} {...ROW} data-slot="profile-identity">
            <SharedBorderRowCell className="flex-1 text-xs"><Online text={text} /></SharedBorderRowCell>
            <SharedBorderRowCell><Badge text={text(`course.identity.${kind}` as "course.identity.anonymous")} /></SharedBorderRowCell>
          </SharedBorderRow>
          <SharedBorderRow framed={false} wrap {...ROW} data-slot="profile-facts">
            {shown.facts.map((fact) => <SharedBorderRowCell key={fact} className="flex-1 text-xs">{fact}</SharedBorderRowCell>)}
          </SharedBorderRow>
          <SharedBorderRowCell className="course-profile-meta m-0">{text("course.home.totalHint")}</SharedBorderRowCell>
          {section("results", text("course.learner.results"))}
          {runs.length === 0 ? <SharedBorderRowCell className="course-profile-meta m-0">{text("course.learner.noRuns")}</SharedBorderRowCell> : results}
          {runs.length === 0 ? null : (
            <SharedBorderRowCell className="flex-col items-stretch p-0">
              <details data-slot="profile-runs" className="course-profile-runs">
                <summary className="px-single"><span id={`${id}-runs`}>{text("course.learner.runs")}</span>&nbsp;({runs.length})</summary>
                <Records fold={60}>
                  <table {...TABLE.table} className="course-fold w-full border-collapse text-sm" aria-labelledby={`${id}-runs`}>
                    <thead {...TABLE.group}>
                      <tr {...TABLE.row}>
                        {columns.map((column) => (
                          <th key={column} {...TABLE.column} className={head}>
                            {text(column)}
                          </th>
                        ))}
                        <th {...TABLE.column} className={head}>
                          <span className="sr-only">{text("course.learner.actions")}</span>
                        </th>
                      </tr>
                    </thead>
                    <tbody {...TABLE.group}>
                      {runs.map((run) => (
                        <RunRow key={run.run} {...props} run={run} at={at} />
                      ))}
                    </tbody>
                  </table>
                </Records>
              </details>
            </SharedBorderRowCell>
          )}
          {section("badges", text("course.learner.badges"))}
          {held.length === 0 ? (
            <SharedBorderRowCell className="course-profile-meta m-0">{text("course.learner.noBadges")}</SharedBorderRowCell>
          ) : (
            <SharedBorderRow as="ul" framed={false} wrap {...ROW} data-slot="profile-badges">
              {held.map(({ badge, award }) => (
                <SharedBorderRowCell as="li" key={badge.id} className="course-profile-badge gap-single">
                  <Glyph emoji={badge.emoji} className="text-lg" />
                  <span className="flex min-w-0 flex-col">
                    <span className="course-profile-badge-label">{localized(badge.label, locale)}</span>
                    <span className="course-profile-meta">{text("course.home.earnedAt", { date: formatDate(award.at, locale) })}</span>
                  </span>
                </SharedBorderRowCell>
              ))}
            </SharedBorderRow>
          )}
          <SharedBorderRow framed={false} wrap {...ROW} data-slot="profile-end">
            <SharedBorderRowCell className="flex-1 p-0"><SwitchIdentity {...props} /></SharedBorderRowCell>
            <SharedBorderRowCell className="flex-1 p-0"><SwitchIdentity {...props} mode="signOut" /></SharedBorderRowCell>
          </SharedBorderRow>
        </SharedBorderRow>
      </section>
    </PageFrame>
  );
}
