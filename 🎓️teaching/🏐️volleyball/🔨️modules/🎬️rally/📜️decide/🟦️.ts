/** 📜️ `decide`: a command against the state projected from the log becomes the events it causes (CQRS with event sourcing, no CRUD).
 *
 * `StartMatch` answers `MatchStarted`. `PlayRally` answers `RallyStarted` (with the resolved choices and the plan), then in time order every `ContactMade`, `BallCrossedNet` and `BallLanded` of the plan, then the consequences of the point: `PointAwarded`, on a side-out `SideOut` and `Rotated`, `SetWon`, `MatchWon` or `SidesSwitched` and `SetStarted`. Undo is not an event: the store replays the log without the last rally.
 * Pure and deterministic: the same state and command give the same events; the optional `at` of a command is stamped on every event it causes and 0 when absent.
 *
 * @see ../🧭️match/🟦️.ts — `evolve`, the scoring rules
 * @see ../🗺️plan/🟦️.ts — the rally plan
 * @see ../../../🧬️schema/🎬️match/🔣️.json — the contract */
import type { Command, MatchEvent, MatchStartedPayload, PlayRally, Rotation, StartMatch } from "../../../🧬️schema/🎬️match/🟦️.ts";
import { systemById } from "../../🔄️rotation/🟦️.ts";
import { evolve, pointBodies, serverRole, teamOf, type Body, type MatchState } from "../🧭️match/🟦️.ts";
import { planRally } from "../🗺️plan/🟦️.ts";

const seal = (state: MatchState, at: number, bodies: readonly Body[]): MatchEvent[] =>
  bodies.map((b, i) => ({ v: 1, id: `${state.matchId}:${state.seq + i + 1}`, seq: state.seq + i + 1, at, type: b.type, payload: b.payload }) as MatchEvent);

const start = (state: MatchState, c: StartMatch): MatchEvent[] => {
  if (state.started) throw new RangeError("the match has started already");
  const system = systemById(c.system);
  if (system.discipline !== c.discipline) throw new RangeError(`system ${c.system} is not played ${c.discipline}`);
  if (!system.roles.some((r) => r.id === c.ourRole)) throw new RangeError(`role ${c.ourRole} is not in ${c.system}`);
  const seed = c.seed ?? 1;
  const max = c.discipline === "indoor" ? 6 : 2;
  const home = c.startRotation, away = c.opponentRotation ?? 1;
  if (home > max || away > max) throw new RangeError(`rotation is at most ${max}`);
  const payload: MatchStartedPayload = {
    matchId: c.id ?? `m${seed}`, discipline: c.discipline, netHeight: c.netHeight, system: c.system, ourRole: c.ourRole, rotation: { home: home as Rotation, away: away as Rotation }, serving: teamOf(c.serving), bestOf: c.bestOf ?? (c.discipline === "indoor" ? 5 : 3), seed,
  };
  return seal({ ...state, matchId: payload.matchId, seq: 0 }, c.at ?? 0, [{ type: "MatchStarted", payload }]);
};

const play = (state: MatchState, c: PlayRally): MatchEvent[] => {
  if (!state.started) throw new RangeError("the match has not started");
  if (state.winner) throw new RangeError("the match is over");
  const { plan, choices } = planRally(state, c.choices);
  const rally = state.rally + 1;
  const timed: { t: number; order: number; body: Body }[] = [
    ...plan.steps.map((s) => ({ t: s.t, order: 0, body: { type: "ContactMade", payload: { rally, index: s.index, player: { team: s.team, role: s.role }, technique: s.technique, t: s.t, at: s.at } } as Body })),
    ...plan.crossings.map((x) => ({ t: x.t, order: 1, body: { type: "BallCrossedNet", payload: { rally, from: x.from, t: x.t, clearanceM: x.clearanceM } } as Body })),
    { t: plan.landing.t, order: 2, body: { type: "BallLanded", payload: { rally, side: plan.landing.side, inBounds: plan.landing.inBounds, t: plan.landing.t, position: plan.landing.position } } },
  ];
  timed.sort((a, b) => a.t - b.t || a.order - b.order);
  const bodies: Body[] = [
    { type: "RallyStarted", payload: { rally, set: state.set, server: { team: plan.serving, role: serverRole(state, plan.serving) as never }, choices, plan } },
    ...timed.map((e) => e.body),
    ...pointBodies(state, plan.winner, rally),
  ];
  return seal(state, c.at ?? 0, bodies);
};

/** 📜️ The events a command causes in a state; throws a `RangeError` for a command the state or the rules reject. */
export const decide = (state: MatchState, command: Command): MatchEvent[] => (command.type === "StartMatch" ? start(state, command) : play(state, command));

/** 🔁️ Decides a command and folds its events: the next state and the events. */
export const apply = (state: MatchState, command: Command): { readonly state: MatchState; readonly events: MatchEvent[] } => {
  const events = decide(state, command);
  return { state: events.reduce(evolve, state), events };
};
