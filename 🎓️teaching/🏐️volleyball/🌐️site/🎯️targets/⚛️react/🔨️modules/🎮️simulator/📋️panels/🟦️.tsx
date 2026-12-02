/** 📋️ The panels around the stage: the score with the set and the rotation indicator, "your task now", and the event log with undo.
 * The score and the last decision are a polite live region, so every decision is announced once. The log is an ordered list of what happened, newest first; undo replays the match without its last decision.
 *
 * @see ../../🔌️library/🎬️match/🟦️.ts — the match these panels project
 */
import type { ReactElement } from "react";
import { logOf, type LogLine, type MatchView } from "../../🔌️library/🎬️match/🟦️.ts";
import { formatLength, type Language, type Translate } from "../../🌐️i18n/🟦️.ts";
import { Bar, Button, Cell, Tag } from "../../🪟️chrome/🟦️.tsx";
import { useSite } from "../../🧭️context/🟦️.tsx";
import type { Units } from "../../💾️persistence/🟦️.ts";

/** 📰️ One log line in the reader's words; `technique` names a catalog technique id. */
export function describeLine(line: LogLine, t: Translate, techniqueName: (id: string) => string): string {
  switch (line.kind) {
    case "rally": return t(line.server === "us" ? "log.rallyServing" : "log.rallyReceiving", { rally: line.rally, role: t(`role.${line.role}`), technique: techniqueName(line.technique) });
    case "landed": return t(`log.landed${line.inBounds ? "In" : "Out"}${line.side === "us" ? "Us" : "Them"}`);
    case "point": return t(line.winner === "us" ? "log.pointUs" : "log.pointThem", { us: line.us, them: line.them });
    case "side-out": return t(line.team === "us" ? "log.sideOutUs" : "log.sideOutThem");
    case "rotated": return t(line.team === "us" ? "log.rotatedUs" : "log.rotatedThem", { rotation: line.rotation });
    case "sides-switched": return t(line.reason === "set" ? "log.switchedSet" : "log.switchedPoints");
    case "set-won": return t(line.team === "us" ? "log.setWonUs" : "log.setWonThem", { set: line.set, us: line.us, them: line.them });
    case "match-won": return t(line.team === "us" ? "log.matchWonUs" : "log.matchWonThem", { us: line.us, them: line.them });
  }
}

/** 📊️ The score and the rotation indicator. */
export function Scoreboard(props: { readonly match: MatchView; readonly last: string | null }): ReactElement {
  const { t } = useSite();
  const { match } = props;
  const rotation = match.system.rotations.find((entry) => entry.id === match.rotation)?.name ?? "";
  return (
    <section aria-labelledby="score-title" data-volleyball-score="" className="flex flex-col">
      <h2 id="score-title" className="sr-only">{t("score.title")}</h2>
      <Cell className="items-center justify-between gap-double">
        <div className="flex items-baseline gap-double font-mono" aria-label={t("score.value", { us: match.points.us, them: match.points.them })}>
          <span className="flex flex-col items-center"><span className="text-[0.65rem] uppercase tracking-wide text-muted-foreground">{t("score.us")}</span><span className="text-3xl font-semibold leading-none">{match.points.us}</span></span>
          <span aria-hidden="true" className="text-xl text-muted-foreground">:</span>
          <span className="flex flex-col items-center"><span className="text-[0.65rem] uppercase tracking-wide text-muted-foreground">{t("score.them")}</span><span className="text-3xl font-semibold leading-none">{match.points.them}</span></span>
        </div>
        <div className="flex flex-col items-end gap-single text-xs">
          <Tag title={t("score.rotation")}>{t("score.rotationValue", { rotation })}</Tag>
          <Tag title={t("score.serve")}>{match.serving ? t("score.weServe") : t("score.theyServe")}</Tag>
          <span className="text-muted-foreground">{t("score.setRally", { set: match.set, rally: match.rally })}</span>
          {match.state.bestOf === 1 ? null : <span className="text-muted-foreground">{t("score.sets", { us: match.sets.us, them: match.sets.them })}</span>}
        </div>
      </Cell>
      <p role="status" aria-live="polite" aria-atomic="true" className={props.last === null ? "sr-only" : "m-0 px-double pb-single text-xs"}>{props.last}</p>
    </section>
  );
}

function place(point: { readonly x: number; readonly z: number }, units: Units, language: Language, t: Translate): string {
  const lateral = point.z === 0 ? t("board.centre") : point.z > 0 ? t("board.right", { distance: formatLength(Math.abs(point.z), units, language) }) : t("board.left", { distance: formatLength(Math.abs(point.z), units, language) });
  return t("task.place", { depth: formatLength(Math.abs(point.x), units, language), lateral });
}

/** 🎯️ "Your task now": where you start, where you go next and why, from the match's player view and the lessons. */
export function TaskCard(props: { readonly match: MatchView }): ReactElement {
  const { t, language, preferences } = useSite();
  const { view } = props.match;
  const roleName = props.match.system.roles.find((role) => role.id === props.match.setup.role)?.name[language] ?? props.match.setup.role;
  const job = view.path.find((hint) => hint.name !== undefined && hint.phase !== props.match.phase)?.name;
  return (
    <section aria-labelledby="task-title" data-volleyball-task="" className="flex flex-col">
      <h2 id="task-title" className="m-0 px-double pt-double font-serif text-base">{t("task.title")}</h2>
      <Cell className="flex-col items-start gap-single">
        <p className="m-0 text-xs text-muted-foreground">{t("task.context", { role: roleName, phase: t(`phase.${props.match.phase}`), rotation: props.match.system.rotations.find((entry) => entry.id === props.match.rotation)?.name ?? "" })}</p>
        {view.onCourt && view.start !== undefined ? <p className="m-0 text-sm font-medium">{view.zone === undefined ? t("task.startBeach", { place: place(view.start, preferences.units, language, t) }) : t("task.start", { place: place(view.start, preferences.units, language, t), zone: String(view.zone) })}</p> : <p className="m-0 text-sm font-medium">{t("task.offCourt")}</p>}
        {job === undefined ? null : <p className="m-0 text-sm">{t("task.job", { job: job[language] })}</p>}
        {view.target !== undefined ? <p className="m-0 text-sm font-medium text-primary">{t("task.moveTo", { place: place(view.target, preferences.units, language, t), phase: t(`phase.${view.next}`) })}</p> : null}
        <p className="m-0 max-w-[70ch] text-sm leading-normal" lang={language}>{view.explanation[language]}</p>
        {view.nextExplanation === undefined ? null : <p className="m-0 max-w-[70ch] text-xs leading-normal text-muted-foreground" lang={language}>{view.nextExplanation[language]}</p>}
      </Cell>
    </section>
  );
}

/** 🧾️ The event log with undo, reset and share. */
export function EventLog(props: { readonly match: MatchView; readonly techniqueName: (id: string) => string; readonly onUndo: () => void; readonly onRestart: () => void; readonly onShare: () => void; readonly shareResult: { readonly link: string; readonly copied: boolean } | null }): ReactElement {
  const { t } = useSite();
  const { match } = props;
  const lines = logOf(match.events, match.system);
  return (
    <section aria-labelledby="log-title" data-volleyball-log="" className="flex min-h-0 flex-col">
      <h2 id="log-title" className="m-0 px-double pt-double font-serif text-base">{t("log.title")}</h2>
      <Bar below="never" className="w-full">
        <Button grouped icon="undo-2" disabled={match.log.commands.length === 0} aria-keyshortcuts="Control+Z" onClick={props.onUndo}>{t("log.undo")}</Button>
        <Button grouped icon="link" onClick={props.onShare}>{t("log.share")}</Button>
        <Button grouped icon="rotate-ccw" onClick={props.onRestart}>{t("log.restart")}</Button>
      </Bar>
      {props.shareResult === null ? null : props.shareResult.copied ? <p role="status" className="m-0 px-double py-single text-xs">{t("log.copied")}</p> : <div className="flex min-w-0 flex-col gap-single px-double py-single"><label htmlFor="share-link" role="status" className="text-xs">{t("log.copyManually")}</label><input id="share-link" className="min-w-0 w-full" readOnly value={props.shareResult.link} onFocus={(event) => event.currentTarget.select()} onClick={(event) => event.currentTarget.select()} /></div>}
      {lines.length === 0 ? <Cell className="text-xs text-muted-foreground">{t("log.empty")}</Cell> : (
        <ol className="m-0 max-h-64 list-none overflow-auto p-0" tabIndex={0} aria-label={t("log.title")}>
          {[...lines].reverse().map((line, index) => <li key={`${lines.length - index}`} data-shared-border-cell="" className="px-double py-single text-xs">{describeLine(line, t, props.techniqueName)}</li>)}
        </ol>
      )}
    </section>
  );
}
