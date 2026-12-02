/** 🧭️ The match state machine: the state, `evolve` (one event folded into the state), the FIVB scoring and rotation rules as event generators, and the projections (score, sets, rotations, server, player view).
 *
 * Rules: rally point scoring. Indoor: best of 5 sets, a set is won at 25 points with a lead of 2, the 5th set at 15; sides change after every set and in the deciding set when the first team reaches 8. Beach: best of 3, 21 points, the 3rd set at 15, sides change every 7 points (every 5 in the deciding set) and after every set. A side-out (the receiving team wins the rally) moves the winner one zone clockwise (`rotate`), on the beach the other player of the pair serves next. The first server of set `n` alternates with the set.
 * Pure and deterministic: no clock, no randomness; every number comes from the events.
 *
 * @see https://www.fivb.com — FIVB Official Volleyball Rules 2025-2028, Rule 6 (scoring, winning a set and the match) and Rule 7 (rotation); Beach Volleyball Rules, Rule 12 (court change)
 * @see ../../🔄️rotation/🟦️.ts — zones, rotation and the player view
 * @see ../../../🧬️schema/🎬️match/🟦️.ts — the events */
import { NET_HEIGHT_M, type MatchEvent, type NetHeight, type PlayerRef, type Rotation, type Rotations, type Role, type Score, type Side, type SystemId, type Team, type Command, type Discipline } from "../../../🧬️schema/🎬️match/🟦️.ts";
import { courtLineup, nextRotation, playerView, systemById, type Phase, type PlayerView, type RoleId, type Zone } from "../../🔄️rotation/🟦️.ts";

/** 📏️ The scoring rules of a discipline. */
export interface SetRules {
  readonly setsToWin: number;
  readonly points: number;
  readonly decidingPoints: number;
  readonly winBy: number;
}

/** 📏️ The rules of `discipline` for a match of `bestOf` sets. */
export const rulesOf = (discipline: Discipline, bestOf: 1 | 3 | 5): SetRules => ({ setsToWin: (bestOf + 1) / 2, points: discipline === "indoor" ? 25 : 21, decidingPoints: 15, winBy: 2 });

/** 🧭️ The state of a match, folded from its events. */
export interface MatchState {
  readonly started: boolean;
  readonly matchId: string;
  readonly discipline: Discipline;
  readonly netHeight: NetHeight | null;
  readonly netHeightM: number;
  readonly system: SystemId;
  readonly ourRole: Role;
  readonly seed: number;
  readonly bestOf: 1 | 3 | 5;
  readonly rules: SetRules;
  readonly initialRotation: Rotations;
  readonly firstServer: Team;
  readonly rotation: Rotations;
  readonly serving: Team;
  readonly set: number;
  readonly points: Score;
  readonly sets: Score;
  readonly scores: readonly Score[];
  readonly rally: number;
  readonly seq: number;
  readonly switches: number;
  readonly winner: Team | null;
}

/** 🆕️ The state before `StartMatch`. */
export const INITIAL_STATE: MatchState = {
  started: false, matchId: "", discipline: "indoor", netHeight: null, netHeightM: NET_HEIGHT_M.men, system: "5-1", ourRole: "S", seed: 0, bestOf: 5, rules: rulesOf("indoor", 5), initialRotation: { home: 1, away: 1 }, firstServer: "home",
  rotation: { home: 1, away: 1 }, serving: "home", set: 1, points: { home: 0, away: 0 }, sets: { home: 0, away: 0 }, scores: [], rally: 0, seq: 0, switches: 0, winner: null,
};

/** 🔁️ The other team. */
export const other = (team: Team): Team => (team === "home" ? "away" : "home");
/** 🔁️ The team of a side. */
export const teamOf = (side: Side): Team => (side === "us" ? "home" : "away");

/** ✉️ The type and payload of an event, without its envelope. */
export type Body = MatchEvent extends infer E ? (E extends MatchEvent ? Pick<E, "type" | "payload"> : never) : never;

/** 🏆️ Whether the set with `target` points is decided in favour of `own`. */
const decided = (own: number, opp: number, target: number, winBy: number): boolean => own >= target && own - opp >= winBy;

/** 🎯️ Whether the current set is the deciding one. */
export const isDeciding = (s: MatchState): boolean => s.bestOf > 1 && s.set === s.bestOf;
/** 🎯️ The points that win the current set. */
export const setTarget = (s: MatchState): number => (isDeciding(s) ? s.rules.decidingPoints : s.rules.points);
/** 🎯️ The first server of set `n`: the teams alternate. */
export const setServer = (s: MatchState, n: number): Team => (n % 2 === 1 ? s.firstServer : other(s.firstServer));

const reduce = (s: MatchState, e: Body, seq: number): MatchState => {
  switch (e.type) {
    case "MatchStarted": {
      const p = e.payload;
      return { ...INITIAL_STATE, started: true, matchId: p.matchId, discipline: p.discipline, netHeight: p.netHeight, netHeightM: NET_HEIGHT_M[p.netHeight], system: p.system, ourRole: p.ourRole, seed: p.seed, bestOf: p.bestOf, rules: rulesOf(p.discipline, p.bestOf), initialRotation: p.rotation, firstServer: p.serving, rotation: p.rotation, serving: p.serving, seq };
    }
    case "SetStarted":
      return { ...s, seq, set: e.payload.set, points: { home: 0, away: 0 }, serving: e.payload.serving, rotation: e.payload.rotation, switches: 0 };
    case "RallyStarted":
      return { ...s, seq, rally: e.payload.rally };
    case "PointAwarded":
      return { ...s, seq, points: { ...s.points, [e.payload.team]: s.points[e.payload.team] + 1 } };
    case "SideOut":
      return { ...s, seq, serving: e.payload.team };
    case "Rotated":
      return { ...s, seq, rotation: { ...s.rotation, [e.payload.team]: e.payload.rotation } };
    case "SidesSwitched":
      return { ...s, seq, switches: s.switches + 1 };
    case "SetWon":
      return { ...s, seq, sets: { ...s.sets, [e.payload.team]: s.sets[e.payload.team] + 1 }, scores: [...s.scores, e.payload.score] };
    case "MatchWon":
      return { ...s, seq, winner: e.payload.team };
    default:
      return { ...s, seq };
  }
};

/** ➡️ Folds one event into the state. */
export const evolve = (state: MatchState, event: MatchEvent): MatchState => reduce(state, event, event.seq);

/** ➡️ Folds event bodies (as {@link pointBodies} builds them) into the state. */
export const advance = (state: MatchState, bodies: readonly Body[]): MatchState => bodies.reduce((s, b) => reduce(s, b, s.seq + 1), state);

/** 📚️ Folds a whole log. */
export const project = (events: readonly MatchEvent[], from: MatchState = INITIAL_STATE): MatchState => events.reduce(evolve, from);

/** ⚖️ The events that follow a rally won by `winner`: the point, on a side-out the change of serve and the rotation, the end of a set or the match, and a change of sides. */
export const pointBodies = (state: MatchState, winner: Team, rally: number): Body[] => {
  const out: Body[] = [];
  let s = state;
  const push = (b: Body): void => {
    out.push(b);
    s = reduce(s, b, s.seq);
  };
  push({ type: "PointAwarded", payload: { rally, team: winner } });
  if (winner !== s.serving) {
    push({ type: "SideOut", payload: { team: winner } });
    push({ type: "Rotated", payload: { team: winner, rotation: nextRotation(systemById(s.system), s.rotation[winner] as never) as Rotation } });
  }
  const own = s.points[winner], opp = s.points[other(winner)];
  if (decided(own, opp, setTarget(s), s.rules.winBy)) {
    push({ type: "SetWon", payload: { set: s.set, team: winner, score: { ...s.points } } });
    if (s.sets[winner] >= s.rules.setsToWin) push({ type: "MatchWon", payload: { team: winner, sets: { ...s.sets } } });
    else {
      push({ type: "SidesSwitched", payload: { set: s.set, reason: "set", totalPoints: s.points.home + s.points.away } });
      push({ type: "SetStarted", payload: { set: s.set + 1, serving: setServer(s, s.set + 1), rotation: s.initialRotation } });
    }
    return out;
  }
  const total = s.points.home + s.points.away;
  const due = s.discipline === "indoor" ? isDeciding(s) && own === 8 && opp < 8 : total % (isDeciding(s) ? 5 : 7) === 0;
  if (due) push({ type: "SidesSwitched", payload: { set: s.set, reason: "points", totalPoints: total } });
  return out;
};

/** 🧢️ The role that serves for `team` in the current state: the player in zone 1 (indoor) or the pair member whose turn it is (beach). */
export const serverRole = (state: MatchState, team: Team): RoleId => {
  const system = systemById(state.system);
  const rotation = state.rotation[team] as never;
  return system.discipline === "indoor" ? courtLineup(system, rotation, "serve")[1] : rotation === 1 ? "P1" : "P2";
};

/** 🧢️ The player who serves in the current state. */
export const servingPlayer = (state: MatchState): PlayerRef => ({ team: state.serving, role: serverRole(state, state.serving) as Role });

/** 🧑️ The roles on the court of `team` during the rally: the line-up of the serve phase for the serving team, of the receive phase for the receiving team. */
export const rolesOnCourt = (state: MatchState, team: Team, phase: Phase = team === state.serving ? "serve" : "receive"): readonly RoleId[] => {
  const system = systemById(state.system);
  return system.discipline === "indoor" ? (Object.values(courtLineup(system, state.rotation[team] as never, phase)) as RoleId[]) : ["P1", "P2"];
};

/** 🔢️ The zone of every on-court role of a team (indoor). */
export const zonesOf = (state: MatchState, team: Team, phase: Phase = team === state.serving ? "serve" : "receive"): Readonly<Partial<Record<RoleId, Zone>>> => {
  const system = systemById(state.system);
  if (system.discipline !== "indoor") return {};
  const lineup = courtLineup(system, state.rotation[team] as never, phase);
  return Object.fromEntries(([1, 2, 3, 4, 5, 6] as Zone[]).map((z) => [lineup[z], z]));
};

/** 📊️ The score of the match: points of the current set, sets won, finished set scores. */
export const scoreOf = (state: MatchState): { readonly set: number; readonly points: Score; readonly sets: Score; readonly scores: readonly Score[]; readonly status: "idle" | "playing" | "finished" } => ({
  set: state.set, points: state.points, sets: state.sets, scores: state.scores, status: !state.started ? "idle" : state.winner ? "finished" : "playing",
});

/** 🔄️ The rotation of both teams. */
export const rotationsOf = (state: MatchState): Rotations => state.rotation;

/** 👤️ What our role sees now: where it starts, where it goes next and why (serve phase while we serve, receive phase while we receive). */
export const projectPlayerView = (state: MatchState, role: Role = state.ourRole): PlayerView =>
  playerView(systemById(state.system), role as RoleId, { rotation: state.rotation.home as never, phase: state.serving === "home" ? "serve" : "receive", serving: state.serving === "home" });

/** 🔁️ The commands that rebuild a log: `StartMatch` from `MatchStarted`, `PlayRally` (with the resolved choices) from every `RallyStarted`. */
export const commandsOf = (events: readonly MatchEvent[]): Command[] =>
  events.flatMap((e): Command[] => {
    if (e.type === "MatchStarted") {
      const p = e.payload;
      return [{ type: "StartMatch", id: p.matchId, discipline: p.discipline, netHeight: p.netHeight, system: p.system, ourRole: p.ourRole, startRotation: p.rotation.home, opponentRotation: p.rotation.away, serving: p.serving === "home" ? "us" : "them", bestOf: p.bestOf, seed: p.seed, at: e.at }];
    }
    return e.type === "RallyStarted" ? [{ type: "PlayRally", choices: e.payload.choices, at: e.at }] : [];
  });
