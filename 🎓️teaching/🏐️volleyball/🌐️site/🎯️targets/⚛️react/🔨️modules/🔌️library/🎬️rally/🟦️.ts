/** 🎬️ The rally on the stage: the rally module plans and choreographs it, this door adds what the teaching needs — labels in translation keys, the reader's path and next spot, the guides of the overlap rule — and cuts the timeline at the decision boundary so the chosen action and the rotation are visible.
 *
 * A preview is planned with the draft choices (the outcome `dug` and a winner when none is chosen); the committed rally is choreographed from the plan stored in its `RallyStarted` event. Both honour an `AbortSignal` and report progress.
 *
 * @see ../../../../../../🔨️modules/🎬️rally/🟦️.ts — `planRally`, `choreograph`
 * @see ../🎬️match/🟦️.ts — the match
 */
import { choreograph, planRally } from "../../../../../../🔨️modules/🎬️rally/🟦️.ts";
import { courtLineup, formation, type Zone } from "../../../../../../🔨️modules/🔄️rotation/🟦️.ts";
import type { Guide, Marker, Timeline, Arrow } from "../../../../../../🧬️schema/🎬️timeline/🟦️.ts";
import type { RallyPlan } from "../../../../../../🧬️schema/🎬️match/🟦️.ts";
import type { MatchState, MatchView, Control } from "../🎬️match/🟦️.ts";
import { defaultOutcome, legalWinners } from "../🎬️match/🟦️.ts";
import type { AttackOutcome, RallyChoices, ReceptionQuality, ServeTechnique, SetChoice, Side } from "../🟦️.ts";

/** 📝️ The finer choices of the rally to come; every one can be unset. */
export type Draft = { readonly serve?: ServeTechnique; readonly quality?: ReceptionQuality; readonly set?: SetChoice; readonly outcome?: AttackOutcome };

/** 🎬️ A rally ready for the stage. */
export type StagedRally = { readonly timeline: Timeline; readonly plan: RallyPlan; readonly landingS: number };

const FRONT_BACK: readonly (readonly [Zone, Zone])[] = [[2, 1], [3, 6], [4, 5]];
const LEFT_RIGHT: readonly (readonly [Zone, Zone])[] = [[4, 3], [3, 2], [5, 6], [6, 1]];
const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** 🎲️ The choices of a rally the reader decides: the draft with the winner, and the outcome that follows from the winner when none was chosen. */
export function choicesOf(draft: Draft, winner: Side, serving: boolean): RallyChoices {
  return {
    winner,
    attackOutcome: draft.outcome ?? defaultOutcome(serving, winner),
    ...(draft.serve === undefined ? {} : { serveTechnique: draft.serve }),
    ...(draft.quality === undefined ? {} : { receptionQuality: draft.quality }),
    ...(draft.set === undefined ? {} : { setChoice: draft.set }),
  };
}

/** 👁️ The choices of the preview: the draft, the outcome `dug` when none was chosen, and the winner the outcome implies (us for a dug ball). */
export function previewChoices(draft: Draft, serving: boolean): RallyChoices {
  const outcome = draft.outcome ?? "dug";
  return choicesOf({ ...draft, outcome }, legalWinners(serving, outcome)[0]!, serving);
}

const slug = (role: string): string => role.toLowerCase();

function overlapGuides(match: MatchView, untilS: number): Guide[] {
  if (match.setup.discipline !== "indoor" || match.serving) return [];
  const zones = courtLineup(match.system, match.rotation, "receive");
  const positions = formation(match.system, match.rotation, "receive");
  const faulty = (a: string, b: string): boolean => match.violations.some((violation) => violation.roles.includes(a as never) && violation.roles.includes(b as never));
  const out: Guide[] = [];
  const segment = (id: string, kind: Guide["kind"], a: Zone, b: Zone, labelKey: string): void => {
    const ra = zones[a]!;
    const rb = zones[b]!;
    const pa = positions[ra];
    const pb = positions[rb];
    if (pa === undefined || pb === undefined) return;
    out.push({ id, kind, from: { x: pa.x, y: 0, z: pa.z }, to: { x: pb.x, y: 0, z: pb.z }, status: faulty(ra, rb) ? "fault" : "ok", playerIds: [`home-${slug(ra)}`, `home-${slug(rb)}`], labelKey, fromS: 0, toS: untilS });
  };
  FRONT_BACK.forEach(([front, back]) => segment(`fb-${front}-${back}`, "overlap-column", front, back, "guide.frontBack"));
  LEFT_RIGHT.forEach(([left, right]) => segment(`lr-${left}-${right}`, "overlap-row", left, right, "guide.leftRight"));
  return out;
}

function stage(match: MatchView, state: MatchState, plan: RallyPlan, raw: Timeline): StagedRally {
  const landingS = plan.landing.t;
  const labelled: Record<string, string> = { "serve-spot": "marker.serveSpot", landing: "marker.landing", "next-target": "marker.yourTarget", "next-start": "arrow.yourPath" };
  const serveS = plan.steps[0]?.t ?? 1;
  const own = `home-${slug(match.setup.role)}`;
  const view = match.view;
  const markers: Marker[] = (raw.markers ?? []).map((marker) => ({ ...marker, ...(labelled[marker.id] === undefined ? {} : { labelKey: labelled[marker.id]! }) }));
  const arrows: Arrow[] = (raw.arrows ?? []).map((arrow) => ({ ...arrow, ...(labelled[arrow.id] === undefined ? {} : { labelKey: labelled[arrow.id]! }) }));
  if (view.onCourt && view.path.length > 1) arrows.push({ id: "your-path", kind: "movement", playerId: own, points: view.path.map((hint) => ({ x: hint.at.x, y: 0, z: hint.at.z })), labelKey: "arrow.yourPath", fromS: 0, toS: landingS });
  if (view.target !== undefined) markers.push({ id: "your-target", kind: "target", position: { x: view.target.x, y: 0, z: view.target.z }, playerId: own, labelKey: "marker.yourTarget", fromS: 0, toS: landingS });
  void state;
  return { timeline: { ...raw, markers, arrows, guides: [...(raw.guides ?? []), ...overlapGuides(match, serveS)] }, plan, landingS };
}

/** ✂️ The first decision-dependent action: an unspecified outcome or a dug ball branches after the serve, and a fixed point at its landing. */
export function decisionTime(plan: RallyPlan, draft: Draft): number {
  if (draft.outcome === undefined || draft.outcome === "dug") return plan.steps.find((step) => step.kind === "serve")!.t;
  return plan.landing.t;
}

/** 👁️ The preview ends at the decision boundary. Rejects with the signal's reason when cancelled. */
export async function previewRally(match: MatchView, draft: Draft, control: Control = {}): Promise<StagedRally> {
  await tick();
  control.signal?.throwIfAborted();
  const { plan } = planRally(match.state, previewChoices(draft, match.serving));
  await tick();
  const raw = choreograph(match.state, plan, match.state.seed + match.state.rally, { ...(control.signal === undefined ? {} : { signal: control.signal }), progress: (fraction, label) => control.onProgress?.(fraction, label) });
  const staged = stage(match, match.state, plan, raw);
  const durationS = Math.min(raw.durationS, decisionTime(plan, draft));
  return { ...staged, timeline: { ...staged.timeline, durationS, events: (staged.timeline.events ?? []).filter((event) => event.timeS <= durationS) } };
}

/** 🏁️ The result of a decided rally: the whole choreography from the state before it and the plan stored in its events; the stage resumes it at the preview boundary. */
export async function resultRally(before: MatchView, plan: RallyPlan, control: Control = {}): Promise<StagedRally> {
  await tick();
  const raw = choreograph(before.state, plan, before.state.seed + before.state.rally, { ...(control.signal === undefined ? {} : { signal: control.signal }), progress: (fraction, label) => control.onProgress?.(fraction, label) });
  return stage(before, before.state, plan, raw);
}
