/** 🗳️ The decision bar: after each rally the reader says who won it ("We win" / "They win") and may add how it was played — the serve, how well it was received, the set and how the attack ended. The choices are a draft that also scripts the next rally on the stage; deciding appends one `PlayRally` to the match and clears the draft.
 * The rules bind the choices: a kill and a serve error are won by the receiving team, an ace, a blocked attack and an attack error by the serving team, a dug ball by either. The button of the side that cannot win is disabled and says why; nothing is chosen by colour alone and every button is at least 44 px high on a touch device.
 *
 * @see ../../🔌️library/🎬️rally/🟦️.ts — the draft and the choices
 * @see ../../🔌️library/🎬️match/🟦️.ts — the legal winners
 */
import type { ReactElement } from "react";
import { legalWinners, type MatchView } from "../../🔌️library/🎬️match/🟦️.ts";
import { choicesOf, type Draft } from "../../🔌️library/🎬️rally/🟦️.ts";
import { OUTCOMES, QUALITIES, SERVES_OF, SET_CHOICES, type RallyChoices, type Side } from "../../🔌️library/🟦️.ts";
import { Bar, Button, Notice, Segmented } from "../../🪟️chrome/🟦️.tsx";
import { useSite } from "../../🧭️context/🟦️.tsx";

function Choice<T extends string>(props: { readonly label: string; readonly options: readonly T[]; readonly value: T | undefined; readonly name: (option: T) => string; readonly onChange: (value: T | undefined) => void }): ReactElement {
  const { t } = useSite();
  return (
    <div className="flex flex-col">
      <Segmented label={props.label} value={props.value ?? null} onChange={(value) => props.onChange(value === props.value ? undefined : value)} options={props.options.map((option) => ({ value: option, label: props.name(option) }))} />
      {props.value === undefined ? null : <Button variant="quiet" icon="x" className="self-start" onClick={() => props.onChange(undefined)}>{t("decide.clear", { label: props.label })}</Button>}
    </div>
  );
}

/** 🗳️ The decision bar of a match. `ready` says the rally on the stage has been watched to its end. */
export function DecisionBar(props: { readonly match: MatchView; readonly draft: Draft; readonly onDraft: (draft: Draft) => void; readonly onDecide: (choices: RallyChoices) => void; readonly ready: boolean; readonly busy: boolean }): ReactElement {
  const { t } = useSite();
  const { draft, match } = props;
  const legal = legalWinners(match.serving, draft.outcome);
  const decide = (winner: Side): void => props.onDecide(choicesOf(draft, winner, match.serving));
  const noReception = draft.outcome === "ace" || draft.outcome === "serve-error";
  if (match.winner !== null) return <section aria-labelledby="decide-title" data-volleyball-decisions="" className="flex flex-col"><h2 id="decide-title" className="sr-only">{t("decide.title")}</h2><Notice kind="info" title={t(match.winner === "us" ? "decide.matchWonUs" : "decide.matchWonThem")} className="m-double">{t("decide.matchOver")}</Notice></section>;
  return (
    <section aria-labelledby="decide-title" data-volleyball-decisions="" className="flex flex-col">
      <h2 id="decide-title" className="m-0 px-double py-single font-serif text-base">{t("decide.title")}</h2>
      <p className="m-0 px-double pb-single text-xs text-muted-foreground">{props.ready ? t("decide.ready") : t("decide.hint")}</p>
      <Bar below="never" className="w-full">
        <Button grouped variant="primary" icon="check" className="min-h-11 flex-1 whitespace-normal" disabled={props.busy || !props.ready || !legal.includes("us")} aria-describedby={legal.includes("us") ? undefined : "decide-why"} onClick={() => decide("us")}>{t("decide.weWin")}</Button>
        <Button grouped icon="x" className="min-h-11 flex-1 whitespace-normal" disabled={props.busy || !props.ready || !legal.includes("them")} aria-describedby={legal.includes("them") ? undefined : "decide-why"} onClick={() => decide("them")}>{t("decide.theyWin")}</Button>
      </Bar>
      {legal.length === 2 ? null : <p id="decide-why" role="status" className="m-0 px-double py-single text-xs text-muted-foreground">{t("decide.bound", { outcome: t(`outcome.${draft.outcome!}`), side: t(legal[0] === "us" ? "side.us" : "side.them") })}</p>}
      <details className="group" open={draft.serve !== undefined || draft.set !== undefined || draft.outcome !== undefined || draft.quality !== undefined ? true : undefined}>
        <summary className="min-h-11 cursor-pointer px-double py-single text-xs font-medium leading-[2.5]">{t("decide.finer")}</summary>
        <Choice label={match.serving ? t("decide.serve") : t("decide.theirServe")} options={SERVES_OF[match.setup.discipline]} value={draft.serve} name={(option) => t(`serve.${option}`)} onChange={(serve) => props.onDraft({ ...draft, serve })} />
        {noReception ? null : <Choice label={t("decide.quality")} options={QUALITIES} value={draft.quality} name={(option) => t(`quality.${option}`)} onChange={(quality) => props.onDraft({ ...draft, quality })} />}
        {noReception || match.setup.discipline === "beach" ? null : <Choice label={t("decide.set")} options={SET_CHOICES} value={draft.set} name={(option) => t(`set.${option}`)} onChange={(set) => props.onDraft({ ...draft, set })} />}
        <Choice label={t("decide.outcome")} options={OUTCOMES} value={draft.outcome} name={(option) => t(`outcome.${option}`)} onChange={(outcome) => props.onDraft({ ...draft, outcome })} />
      </details>
    </section>
  );
}
