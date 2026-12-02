/** 🎬️ Typed twin of `./🔣️.json` (`semio.volleyball.match/v1`): the commands, the events with their versioned envelope and the rally plan the choreographer realises.
 *
 * Frame: metres, origin at the court centre on the floor, `x` towards the opponent (net at `x = 0`, our side `x < 0`), `y` up, `z` to the right of a player on our side who faces the net. `home` is our team and always plays at `x < 0`, `away` is the opponent; rally time is seconds from the start of the rally.
 *
 * @see ./🔣️.json — the normative schema
 * @see ../🎬️timeline/🟦️.ts — the Timeline the choreographer writes from a plan
 * @see ../../🔨️modules/🎬️rally/🟦️.ts — `decide`, `evolve` and `choreograph` */
import type { Vec3 } from "../🎬️timeline/🟦️.ts";
import type { Discipline } from "../🎬️timeline/🟦️.ts";

export type { Discipline, Vec3 };

/** 🕸️ The category whose net height a match is played at; the setup states it, there is no default. */
export type NetHeight = "men" | "women";
/** 📏️ The top of the net in metres by category (FIVB rule 2.1.1). */
export const NET_HEIGHT_M: Readonly<Record<NetHeight, number>> = { men: 2.43, women: 2.24 };

/** 🎽️ `home` plays on our side. */
export type Team = "home" | "away";
/** 🧑️ `us` is the viewer's team (home), `them` the opponent (away). */
export type Side = "us" | "them";
/** 🏐️ The rotation system. */
export type SystemId = "5-1" | "beach-2";
/** 🎭️ A role of the 5-1 or of the beach pair. */
export type Role = "S" | "OPP" | "OH1" | "OH2" | "MB1" | "MB2" | "L" | "P1" | "P2";
/** 🔄️ A rotation: the setter zone `k` (5-1) or the next server `k` (beach). */
export type Rotation = 1 | 2 | 3 | 4 | 5 | 6;
/** 🏐️ A serve technique id of the catalog. */
export type ServeTechnique = "serve-underhand" | "serve-float" | "serve-jump-float" | "serve-topspin" | "serve-jump-topspin" | "serve-sky-ball";
/** 🎯️ How well the serve is received. */
export type ReceptionQuality = "perfect" | "good" | "poor";
/** 🎯️ Where the setter plays the ball. */
export type SetChoice = "outside" | "quick" | "opposite" | "pipe" | "back-row";
/** 🏁️ How the first attack of the rally ends. */
export type AttackOutcome = "kill" | "blocked" | "dug" | "error" | "ace" | "serve-error";

/** 🎲️ The choices of one rally. */
export interface RallyChoices {
  readonly serveTechnique?: ServeTechnique;
  readonly receptionQuality?: ReceptionQuality;
  readonly setChoice?: SetChoice;
  readonly attackOutcome: AttackOutcome;
  readonly winner: Side;
}

/** 🧑️ A player of a team. */
export interface PlayerRef {
  readonly team: Team;
  readonly role: Role;
}

/** 🔢️ A score pair. */
export interface Score {
  readonly home: number;
  readonly away: number;
}

/** 🔄️ The rotation of each team. */
export interface Rotations {
  readonly home: Rotation;
  readonly away: Rotation;
}

/** ▶️ Starts a match. `serving` is the side that serves first; `bestOf` defaults to 5 indoor and 3 on the beach. */
export interface StartMatch {
  readonly type: "StartMatch";
  readonly id?: string;
  readonly discipline: Discipline;
  readonly netHeight: NetHeight;
  readonly system: SystemId;
  readonly ourRole: Role;
  readonly startRotation: Rotation;
  readonly opponentRotation?: Rotation;
  readonly serving: Side;
  readonly bestOf?: 1 | 3 | 5;
  readonly seed?: number;
  readonly at?: number;
}

/** 🏐️ Plays one rally from the serve to the point. */
export interface PlayRally {
  readonly type: "PlayRally";
  readonly choices: RallyChoices;
  readonly at?: number;
}

/** 📨️ A command. */
export type Command = StartMatch | PlayRally;

/** ✉️ The versioned envelope of every event. */
export interface Envelope<T extends string, P> {
  readonly v: 1;
  readonly id: string;
  readonly seq: number;
  readonly at: number;
  readonly type: T;
  readonly payload: P;
}

/** 🚩️ Which kind of contact a plan step is. */
export type StepKind = "serve" | "receive" | "set" | "attack" | "dig" | "block";

/** 🤾️ One ball contact of a plan. `at` is the ball position at the contact (the contact anchor of the player), `facingRad` the yaw of the player (before the turn of an aliased clip), `mirror` that the clip is played as its mirror image (a dig to the other side). */
export interface PlanStep {
  readonly index: number;
  readonly kind: StepKind;
  readonly team: Team;
  readonly role: Role;
  readonly technique: string;
  readonly t: number;
  readonly at: Vec3;
  readonly facingRad: number;
  readonly mirror?: boolean;
}

/** 🚀️ One flight of the ball: from `from` at `t0` to `to` after `flightS` seconds; `ballistic` flights are tosses (gravity only). A flight that ends at a contact has `toStep`, otherwise it ends on the floor. */
export interface PlanFlight {
  readonly index: number;
  readonly t0: number;
  readonly flightS: number;
  readonly from: Vec3;
  readonly to: Vec3;
  readonly spin: Vec3;
  readonly wakeSeed: number;
  readonly ballistic?: boolean;
  readonly toStep?: number;
}

/** 🙌️ A reach for the ball that does not touch it (a late dig, a missed block, a jump of a blocker). */
export interface PlanAttempt {
  readonly team: Team;
  readonly role: Role;
  readonly technique: string;
  readonly t: number;
  readonly at: Vec3;
  readonly facingRad: number;
  readonly mirror?: boolean;
}

/** 🏁️ Where and when the ball lands. */
export interface PlanLanding {
  readonly t: number;
  readonly position: Vec3;
  readonly side: Team;
  readonly inBounds: boolean;
}

/** 🕸️ A crossing of the net plane. */
export interface PlanCrossing {
  readonly t: number;
  readonly from: Team;
  readonly clearanceM: number;
}

/** 🗺️ The rally as the choreographer realises it; deterministic in the state before the rally and the choices. */
export interface RallyPlan {
  readonly discipline: Discipline;
  readonly serving: Team;
  readonly receiving: Team;
  readonly server: Role;
  readonly winner: Team;
  readonly leadInS: number;
  readonly steps: readonly PlanStep[];
  readonly flights: readonly PlanFlight[];
  readonly attempts: readonly PlanAttempt[];
  readonly blocks: readonly PlanAttempt[];
  readonly crossings: readonly PlanCrossing[];
  readonly landing: PlanLanding;
  readonly durationS: number;
}

/** 📣️ Payload of `MatchStarted`. */
export interface MatchStartedPayload {
  readonly matchId: string;
  readonly discipline: Discipline;
  readonly netHeight: NetHeight;
  readonly system: SystemId;
  readonly ourRole: Role;
  readonly rotation: Rotations;
  readonly serving: Team;
  readonly bestOf: 1 | 3 | 5;
  readonly seed: number;
}
/** 📣️ Payload of `SetStarted`. */
export interface SetStartedPayload {
  readonly set: number;
  readonly serving: Team;
  readonly rotation: Rotations;
}
/** 📣️ Payload of `RallyStarted`. */
export interface RallyStartedPayload {
  readonly rally: number;
  readonly set: number;
  readonly server: PlayerRef;
  readonly choices: RallyChoices;
  readonly plan: RallyPlan;
}
/** 📣️ Payload of `ContactMade`. */
export interface ContactMadePayload {
  readonly rally: number;
  readonly index: number;
  readonly player: PlayerRef;
  readonly technique: string;
  readonly t: number;
  readonly at: Vec3;
}
/** 📣️ Payload of `BallCrossedNet`. */
export interface BallCrossedNetPayload {
  readonly rally: number;
  readonly from: Team;
  readonly t: number;
  readonly clearanceM: number;
}
/** 📣️ Payload of `BallLanded`. */
export interface BallLandedPayload {
  readonly rally: number;
  readonly side: Team;
  readonly inBounds: boolean;
  readonly t: number;
  readonly position: Vec3;
}
/** 📣️ Payload of `PointAwarded`. */
export interface PointAwardedPayload {
  readonly rally: number;
  readonly team: Team;
}
/** 📣️ Payload of `SideOut`. */
export interface SideOutPayload {
  readonly team: Team;
}
/** 📣️ Payload of `Rotated`. */
export interface RotatedPayload {
  readonly team: Team;
  readonly rotation: Rotation;
}
/** 📣️ Payload of `SidesSwitched`. */
export interface SidesSwitchedPayload {
  readonly set: number;
  readonly reason: "points" | "set";
  readonly totalPoints: number;
}
/** 📣️ Payload of `SetWon`. */
export interface SetWonPayload {
  readonly set: number;
  readonly team: Team;
  readonly score: Score;
}
/** 📣️ Payload of `MatchWon`. */
export interface MatchWonPayload {
  readonly team: Team;
  readonly sets: Score;
}

export type MatchStarted = Envelope<"MatchStarted", MatchStartedPayload>;
export type SetStarted = Envelope<"SetStarted", SetStartedPayload>;
export type RallyStarted = Envelope<"RallyStarted", RallyStartedPayload>;
export type ContactMade = Envelope<"ContactMade", ContactMadePayload>;
export type BallCrossedNet = Envelope<"BallCrossedNet", BallCrossedNetPayload>;
export type BallLanded = Envelope<"BallLanded", BallLandedPayload>;
export type PointAwarded = Envelope<"PointAwarded", PointAwardedPayload>;
export type SideOut = Envelope<"SideOut", SideOutPayload>;
export type Rotated = Envelope<"Rotated", RotatedPayload>;
export type SidesSwitched = Envelope<"SidesSwitched", SidesSwitchedPayload>;
export type SetWon = Envelope<"SetWon", SetWonPayload>;
export type MatchWon = Envelope<"MatchWon", MatchWonPayload>;

/** 📣️ An event of the match log. */
export type MatchEvent = MatchStarted | SetStarted | RallyStarted | ContactMade | BallCrossedNet | BallLanded | PointAwarded | SideOut | Rotated | SidesSwitched | SetWon | MatchWon;

/** 🔖️ The schema id of the match contract. */
export const MATCH_SCHEMA = "semio.volleyball.match/v1" as const;
