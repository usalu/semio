/** 🎬️ The match of a session, played by the rally module: the setup becomes `StartMatch`, every decision a `PlayRally`, `decide` turns each command into events (CQRS with event sourcing) and the projections give score, sets, rotation, who serves, the next phase, what the reader's role does now and the legality of the formation.
 *
 * Undo is not an event: it replays the log without its last decision. Replaying runs the rally physics (10–50 ms per rally), so the replay is incremental — a {@link MatchLog} is extended or cut back to the decisions asked for, reuses every rally it already holds and yields between rallies, reporting progress and honouring an `AbortSignal` (a shared link of forty rallies replays with a progress bar and a cancel button).
 *
 * @see ../../../../../../🔨️modules/🎬️rally/🟦️.ts — `decide`, `apply`, the projections
 * @see ../../💾️persistence/🟦️.ts — where the decisions are persisted
 */
import { INITIAL_STATE, apply, evolve, projectPlayerView, scoreOf, zonesOf, type MatchState } from "../../../../../../🔨️modules/🎬️rally/🟦️.ts";
import { formation, overlapViolations, serveViolations, courtViolations, systemById, type PlayerView, type Positions, type RotationSystem, type Violation } from "../../../../../../🔨️modules/🔄️rotation/🟦️.ts";
import type { MatchEvent, RallyPlan, StartMatch } from "../../../../../../🧬️schema/🎬️match/🟦️.ts";
import type { NetHeight, RallyChoices, RoleId, Rotation, Setup, Side } from "../🟦️.ts";

export type { MatchEvent, MatchState, PlayerView, RallyPlan, RotationSystem, Violation };

/** ⏳️ Progress and cancellation of a long operation. */
export type Control = { readonly signal?: AbortSignal; readonly onProgress?: (fraction: number, label: string) => void };

/** 🧾️ The decisions replayed so far with the state and the events after each: `states[0]` follows `StartMatch`, `states[i]` the i-th rally. */
export type MatchLog = { readonly setup: Setup; readonly commands: readonly RallyChoices[]; readonly states: readonly MatchState[]; readonly events: readonly (readonly MatchEvent[])[] };

/** 🏐️ Where the match stands. */
export type MatchView = {
  readonly log: MatchLog;
  readonly setup: Setup;
  readonly state: MatchState;
  readonly system: RotationSystem;
  readonly rally: number;
  readonly set: number;
  readonly points: { readonly us: number; readonly them: number };
  readonly sets: { readonly us: number; readonly them: number };
  readonly rotation: Rotation;
  readonly net: NetHeight;
  readonly serving: boolean;
  readonly phase: "serve" | "receive";
  readonly winner: Side | null;
  readonly events: readonly MatchEvent[];
  readonly positions: Positions;
  readonly violations: readonly Violation[];
  readonly view: PlayerView;
};

/** 🏐️ The rotation system of a discipline. */
export const systemOf = (discipline: Setup["discipline"]): RotationSystem => systemById(discipline === "beach" ? "beach-2" : "5-1");

const chosenNet = (setup: Setup): never => {
  throw new RangeError(`the setup has no net height (${setup.discipline}, ${setup.role}): the reader chooses it`);
};

/** ▶️ The command that starts the match of a setup; throws when the reader has not chosen the net. */
export const startOf = (setup: Setup): StartMatch => ({ type: "StartMatch", discipline: setup.discipline, netHeight: setup.net ?? chosenNet(setup), system: setup.discipline === "beach" ? "beach-2" : "5-1", ourRole: setup.role, startRotation: setup.rotation, serving: setup.serving ? "us" : "them", bestOf: setup.bestOf, seed: 1 });

const same = (a: RallyChoices, b: RallyChoices): boolean => JSON.stringify(a) === JSON.stringify(b);
const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** ▶️ The log of a setup before any rally. */
export function startLog(setup: Setup): MatchLog {
  const started = apply(INITIAL_STATE, startOf(setup));
  return { setup, commands: [], states: [started.state], events: [started.events] };
}

/** 🔁️ The log of `setup` after `commands`, built on `previous` where it agrees: rallies it already holds are reused, the rest is decided one by one. Rejects with the signal's reason when cancelled. */
export async function replayMatch(setup: Setup, commands: readonly RallyChoices[], control: Control = {}, previous?: MatchLog): Promise<MatchLog> {
  const base = previous !== undefined && JSON.stringify(previous.setup) === JSON.stringify(setup) ? previous : startLog(setup);
  let keep = 0;
  while (keep < base.commands.length && keep < commands.length && same(base.commands[keep]!, commands[keep]!)) keep += 1;
  const states = base.states.slice(0, keep + 1);
  const events = base.events.slice(0, keep + 1);
  for (let index = keep; index < commands.length; index += 1) {
    control.signal?.throwIfAborted();
    control.onProgress?.(index / commands.length, String(index + 1));
    if (index > keep) await tick();
    const done = apply(states[index]!, { type: "PlayRally", choices: commands[index]! });
    states.push(done.state);
    events.push(done.events);
  }
  control.onProgress?.(1, String(commands.length));
  return { setup, commands: [...commands], states, events };
}

/** 🏐️ The match view of a log. */
export function viewOf(log: MatchLog): MatchView {
  const state = log.states[log.states.length - 1]!;
  const system = systemOf(log.setup.discipline);
  const serving = state.serving === "home";
  const phase = serving ? "serve" : "receive";
  const score = scoreOf(state);
  const positions = formation(system, state.rotation.home as Rotation, phase, { serving });
  const feet = Object.fromEntries(Object.entries(positions).map(([role, point]) => [role, { x: point!.x, z: point!.z }])) as Partial<Record<RoleId, { x: number; z: number }>>;
  const violations = serving ? serveViolations(system, feet, state.rotation.home as Rotation) : system.discipline === "indoor" ? overlapViolations(feet, state.rotation.home as Rotation) : courtViolations(feet);
  return {
    log,
    setup: log.setup,
    state,
    system,
    rally: state.rally + 1,
    set: state.set,
    points: { us: score.points.home, them: score.points.away },
    sets: { us: score.sets.home, them: score.sets.away },
    rotation: state.rotation.home as Rotation,
    net: state.netHeight ?? "men",
    serving,
    phase,
    winner: state.winner === null ? null : state.winner === "home" ? "us" : "them",
    events: log.events.flat(),
    positions,
    violations,
    view: projectPlayerView(state, log.setup.role),
  };
}

/** 🏐️ The match view of a setup before any rally (the setup page's preview). */
/** 👀️ The setup as the setup page previews it: formations and zones do not depend on the net, so a net not yet chosen is stood in for by the men's for the preview only. */
const previewable = (setup: Setup): Setup => ({ ...setup, net: setup.net ?? "men" });

export const previewOfSetup = (setup: Setup): MatchView => viewOf(startLog(previewable(setup)));

/** 🔲️ The role standing in each zone of a rotation as the match starts (libero included), for the setup's mini court. */
export function zoneRoles(setup: Setup, rotation: Rotation): Readonly<Record<number, RoleId>> {
  const state = startLog(previewable({ ...setup, rotation })).states[0]!;
  return Object.fromEntries(Object.entries(zonesOf(state, "home")).map(([role, zone]) => [zone, role])) as Record<number, RoleId>;
}

/** 🔄️ The start rotation in which `role` stands in `zone` (the libero stands where the back-row middle blocker he replaces stands); `undefined` when no rotation puts him there. */
export function rotationFor(setup: Setup, role: RoleId, zone: number): Rotation | undefined {
  return ([1, 2, 3, 4, 5, 6] as const).find((rotation) => zoneRoles(setup, rotation)[zone] === role);
}

/** 🏁️ Which side wins a rally that ends as `outcome` says: the serving team wins an ace, a blocked attack and an attack error, the receiving team a kill and a serve error, either wins a dug ball. */
export function legalWinners(serving: boolean, outcome: RallyChoices["attackOutcome"] | undefined): readonly Side[] {
  const server: Side = serving ? "us" : "them";
  const receiver: Side = serving ? "them" : "us";
  switch (outcome) {
    case "ace":
    case "blocked":
    case "error": return [server];
    case "serve-error":
    case "kill": return [receiver];
    default: return ["us", "them"];
  }
}

/** 🎲️ The outcome that follows from the winner when the reader chose none: a kill for the receiver, a blocked attack for the server (both play the whole serve, pass, set and attack). */
export const defaultOutcome = (serving: boolean, winner: Side): RallyChoices["attackOutcome"] => ((winner === "us") === serving ? "blocked" : "kill");

/** 🧾️ One line of the match log, free of language: what happened and the numbers a sentence needs. */
export type LogLine =
  | { readonly kind: "rally"; readonly rally: number; readonly server: Side; readonly role: string; readonly technique: string }
  | { readonly kind: "landed"; readonly rally: number; readonly side: Side; readonly inBounds: boolean }
  | { readonly kind: "point"; readonly rally: number; readonly winner: Side; readonly us: number; readonly them: number }
  | { readonly kind: "side-out"; readonly rally: number; readonly team: Side }
  | { readonly kind: "rotated"; readonly rally: number; readonly team: Side; readonly rotation: string }
  | { readonly kind: "sides-switched"; readonly rally: number; readonly reason: "points" | "set" }
  | { readonly kind: "set-won"; readonly rally: number; readonly team: Side; readonly set: number; readonly us: number; readonly them: number }
  | { readonly kind: "match-won"; readonly rally: number; readonly team: Side; readonly us: number; readonly them: number };

const sideOf = (team: "home" | "away"): Side => (team === "home" ? "us" : "them");

/** 🧾️ The log lines of a match, oldest first: the facts that matter to a reader (the contacts and the crossing of the net are on the stage, not in the log). */
export function logOf(events: readonly MatchEvent[], system: RotationSystem): readonly LogLine[] {
  const lines: LogLine[] = [];
  let state = INITIAL_STATE;
  let rally = 0;
  const name = (team: "home" | "away", rotation: number): string => (team === "home" ? system.rotations.find((entry) => entry.id === rotation)?.name ?? String(rotation) : String(rotation));
  for (const event of events) {
    state = evolve(state, event);
    switch (event.type) {
      case "RallyStarted":
        rally = event.payload.rally;
        lines.push({ kind: "rally", rally, server: sideOf(event.payload.server.team), role: event.payload.server.role, technique: event.payload.choices.serveTechnique ?? "serve-float" });
        break;
      case "BallLanded": lines.push({ kind: "landed", rally, side: sideOf(event.payload.side), inBounds: event.payload.inBounds }); break;
      case "PointAwarded": lines.push({ kind: "point", rally, winner: sideOf(event.payload.team), us: state.points.home, them: state.points.away }); break;
      case "SideOut": lines.push({ kind: "side-out", rally, team: sideOf(event.payload.team) }); break;
      case "Rotated": lines.push({ kind: "rotated", rally, team: sideOf(event.payload.team), rotation: name(event.payload.team, event.payload.rotation) }); break;
      case "SidesSwitched": lines.push({ kind: "sides-switched", rally, reason: event.payload.reason }); break;
      case "SetWon": lines.push({ kind: "set-won", rally, team: sideOf(event.payload.team), set: event.payload.set, us: event.payload.score.home, them: event.payload.score.away }); break;
      case "MatchWon": lines.push({ kind: "match-won", rally, team: sideOf(event.payload.team), us: event.payload.sets.home, them: event.payload.sets.away }); break;
      default: break;
    }
  }
  return lines;
}
