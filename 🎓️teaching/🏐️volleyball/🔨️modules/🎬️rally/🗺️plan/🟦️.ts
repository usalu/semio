/** 🗺️ The rally plan: from the state before a rally and the choices of the dev to the ball contacts, flights, blocks and landing of one rally, deterministic and free of the clock.
 *
 * The plan is physics-aware: every flight is solved with `solveLaunch` on the full ball model and checked with `simulate` against the net, so a serve or a spike that would hit the tape is slowed down (a longer flight) until it clears by 15 cm. Contact times follow from the flight times; the choreographer realises exactly these flights and moves the 12 players to the contact anchors.
 * Rally flow: serve, reception (forearm pass to the setter target, quality perfect | good | poor), set (outside | quick | opposite | pipe | back-row), attack (kill | blocked | dug | error) with a block of the defending front row, and after a dig one counter-attack of the defence. An ace or a serve error ends on the serve.
 * Local frames: every team plans in its own frame (net at `x = 0`, own half `x < 0`, `z` to the right when facing the net); {@link toWorld} maps a point of the away frame (x, z negated) to the world frame.
 *
 * @see ../📋️clips/🟦️.ts — technique timing and contact anchors
 * @see ../../🔄️rotation/🟦️.ts — formations and zones
 * @see ../../🏐️ball/🟦️.ts — `solveLaunch`, `simulate`
 * @see ../../../🧬️schema/🎬️match/🟦️.ts — the plan types */
import type { Discipline, PlanAttempt, PlanCrossing, PlanFlight, PlanStep, RallyChoices, RallyPlan, Role, SetChoice, StepKind, Team, Vec3 } from "../../../🧬️schema/🎬️match/🟦️.ts";
import { BALLS, createBall, createWake, simulate, solveLaunch, type FlightEnvironment, type NetGeometry, type Trajectory } from "../../🏐️ball/🟦️.ts";
import { formation, systemById, type Phase, type RoleId } from "../../🔄️rotation/🟦️.ts";
import { GRAVITY, add, scale, seededRandom, sub, type Vec3 as V } from "../../📐️units/🟦️.ts";
import { contactAnchor, contactAt, mirrorable, nominalLaunch, playedBy, reachOf, travelAt, technique } from "../📋️clips/🟦️.ts";
import { minTime } from "../🏃️motion/🟦️.ts";
import { other, rolesOnCourt, serverRole, zonesOf, type MatchState } from "../🧭️match/🟦️.ts";

/** ⏱️ The least number of seconds from the start of the rally to the start of the serve clip; the plan lengthens it when the server needs more time to reach the court point of the serve clip. */
export const LEAD_IN_S = 0.9;
/** ⏱️ Fixed integration step of every flight (plan and choreography use the same). */
export const FLIGHT_DT = 0.004;
/** 🕸️ Required clearance of a net crossing in metres. */
export const NET_CLEARANCE_M = 0.15;

/** 🏟️ Half length and half width of the lines of a discipline. */
export const linesOf = (d: Discipline): { readonly halfLength: number; readonly halfWidth: number } => (d === "indoor" ? { halfLength: 9, halfWidth: 4.5 } : { halfLength: 8, halfWidth: 4 });

/** 🏟️ The lines and the net of a discipline at a net height in metres. */
export const courtOf = (d: Discipline, netHeightM: number): { readonly halfLength: number; readonly halfWidth: number; readonly net: NetGeometry } => {
  const lines = linesOf(d);
  return { ...lines, net: { netHeightM, halfWidthM: lines.halfWidth } };
};

/** 🌍️ A point of the local frame of `team` in the world frame (the away frame is the home frame turned by 180° about the vertical; the map is its own inverse). */
export const toWorld = (team: Team, p: Vec3): Vec3 => (team === "home" ? p : { x: -p.x, y: p.y, z: -p.z });
/** 🌍️ A yaw of the local frame of `team` in the world frame. */
export const yawWorld = (team: Team, yaw: number): number => (team === "home" ? yaw : yaw + Math.PI);
/** 🧭️ The yaw from `a` to `b` (a heading `(cos, 0, sin)` of the volleyball frame). */
export const yawTo = (a: V, b: V): number => Math.atan2(b.z - a.z, b.x - a.x);
/** ⚖️ The ball and the ground of a discipline. */
export const envOf = (d: Discipline): FlightEnvironment => ({ ball: BALLS[d === "indoor" ? "fivb-indoor" : "fivb-beach"]! });

/** 📍️ The roles of a team on the court with their local foot positions in one phase (`passer` names the beach player who passes): the formation of the rotation, with the libero's slot given to the middle blocker who plays on in the serve phase. */
export const slots = (state: MatchState, team: Team, phase: Phase, passer?: Role): Partial<Record<RoleId, V>> => {
  const system = systemById(state.system);
  const serving = team === state.serving;
  const on = rolesOnCourt(state, team);
  const raw = formation(system, state.rotation[team] as never, phase, { serving, passer: passer as RoleId | undefined }) as Partial<Record<RoleId, V>>;
  const out: Partial<Record<RoleId, V>> = {};
  for (const role of on) out[role] = raw[role] ?? raw.L;
  return out;
};

/** 🎲️ The rally's own generator: a function of the match seed and the rally number. */
export const rngOf = (state: MatchState): (() => number) => seededRandom(Math.imul(state.seed + 1, 0x9e3779b1) ^ Math.imul(state.rally + 1, 0x85ebca6b));

const SERVE_DEFAULT = "serve-float";

/** ✅️ Defaults and consistency of the choices; a poor reception forces a high outside set. Throws a `RangeError` for a choice the rules or the discipline do not allow. */
export const resolveChoices = (state: MatchState, choices: RallyChoices): RallyChoices => {
  const winner = choices.winner === "us" ? "home" : "away";
  const serving = state.serving;
  const serveTechnique = choices.serveTechnique ?? SERVE_DEFAULT;
  if (!technique(serveTechnique).discipline.includes(state.discipline)) throw new RangeError(`${serveTechnique} is not played in ${state.discipline}`);
  const need: Partial<Record<RallyChoices["attackOutcome"], Team>> = { ace: serving, "serve-error": other(serving), kill: other(serving), blocked: serving, error: serving };
  const expected = need[choices.attackOutcome];
  if (expected && expected !== winner) throw new RangeError(`${choices.attackOutcome} is won by ${expected === "home" ? "us" : "them"}`);
  if (choices.attackOutcome === "ace" || choices.attackOutcome === "serve-error") return { serveTechnique, attackOutcome: choices.attackOutcome, winner: choices.winner };
  const receptionQuality = choices.receptionQuality ?? "good";
  const setChoice: SetChoice = receptionQuality === "poor" ? "outside" : (choices.setChoice ?? "outside");
  return { serveTechnique, receptionQuality, setChoice, attackOutcome: choices.attackOutcome, winner: choices.winner };
};

const ballistic = (y0: number, y1: number, apex: number): number => Math.sqrt((2 * (apex - y0)) / GRAVITY) + Math.sqrt((2 * (apex - y1)) / GRAVITY);
const sideOf = (x: number): Team => (x < 0 ? "home" : "away");
const spinOf = (techniqueId: string, team: Team): V => {
  const l = nominalLaunch(techniqueId);
  return toWorld(team, scale(l.spinAxis, l.spinRate));
};

/** 🚀️ A solved and simulated flight. */
export interface Realised {
  readonly launch: ReturnType<typeof solveLaunch>;
  readonly trajectory: Trajectory;
}

/** 🚀️ Solves and simulates one flight of a plan (the choreographer calls it with the same flight and gets the same ball). A flight that ends on the floor continues for `restS` seconds with up to three bounces. */
export const realise = (f: PlanFlight, discipline: Discipline, netHeightM: number, restS = 0, signal?: AbortSignal): Realised => {
  const env = envOf(discipline);
  const wake = createWake(f.wakeSeed);
  const launch = solveLaunch({ from: f.from, to: f.to, spin: f.spin, env, flightTime: f.flightS, wake, dt: FLIGHT_DT, signal });
  const ground = f.toStep === undefined;
  const trajectory = simulate(createBall(f.from, launch.velocity, f.spin, wake, f.t0), env, {
    duration: f.flightS + (ground ? restS : 0), dt: FLIGHT_DT, net: courtOf(discipline, netHeightM).net, netContact: "pass", ...(ground ? { surface: discipline === "indoor" ? "floor" : "sand", maxBounces: 3 } : {}), signal,
  });
  return { launch, trajectory };
};

const netEvent = (r: Realised): { readonly time: number; readonly clearanceM: number; readonly result: string } | undefined => r.trajectory.events.find((e) => e.kind === "net") as never;

/** 🧱️ Builds a plan step by step. */
class Builder {
  readonly steps: PlanStep[] = [];
  readonly flights: PlanFlight[] = [];
  readonly attempts: PlanAttempt[] = [];
  readonly blocks: PlanAttempt[] = [];
  readonly crossings: PlanCrossing[] = [];
  readonly discipline: Discipline;readonly netHeightM: number;readonly rng: () => number;
  constructor(discipline: Discipline, netHeightM: number, rng: () => number) {this.discipline=discipline;this.netHeightM=netHeightM;this.rng=rng;}

  step(kind: StepKind, team: Team, role: Role, techniqueId: string, t: number, at: V, facingRad: number, mirror = false): PlanStep {
    const s: PlanStep = { index: this.steps.length, kind, team, role, technique: techniqueId, t, at, facingRad, ...(mirror ? { mirror } : {}) };
    this.steps.push(s);
    return s;
  }

  seed(): number {
    return Math.floor(this.rng() * 0x7fffffff);
  }

  /** 🚀️ A flight from the last step to `to`, slowed (longer) until it converges and, across the net, clears it. `toStep` names the contact the flight ends at; none means the floor. */
  fly(from: PlanStep, to: V, flightS: number, spin: V, toStep: number | undefined, minS = 0.05): PlanFlight {
    const crosses = Math.sign(from.at.x) !== Math.sign(to.x) && to.x !== 0 && Math.abs(from.at.x) > 0.3;
    let T = Math.max(flightS, minS);
    const seed = this.seed();
    for (let i = 0; i < 60; i++) {
      const f: PlanFlight = { index: this.flights.length, t0: from.t, flightS: T, from: from.at, to, spin, wakeSeed: seed, ...(toStep === undefined ? {} : { toStep }) };
      const r = realise(f, this.discipline, this.netHeightM);
      const ev = netEvent(r);
      const good = r.launch.converged && r.launch.errorM < 0.01 && (!crosses || (ev !== undefined && ev.result === "over" && ev.clearanceM >= NET_CLEARANCE_M));
      if (good) {
        if (ev && (ev.result === "over" || crosses)) this.crossings.push({ t: ev.time, from: sideOf(from.at.x), clearanceM: ev.clearanceM });
        this.flights.push(f);
        return f;
      }
      T += 0.03;
    }
    throw new RangeError(`no flight from ${JSON.stringify(from.at)} to ${JSON.stringify(to)}`);
  }
}

const jitter = (r: () => number, radius: number): V => {
  const a = r() * 2 * Math.PI;
  const d = Math.sqrt(r()) * radius;
  return { x: Math.cos(a) * d, y: 0, z: Math.sin(a) * d };
};

const ATTACK_POINTS: Readonly<Record<Discipline, Readonly<Record<SetChoice, { x: number; z: number }>>>> = {
  indoor: { outside: { x: -0.9, z: -3.4 }, quick: { x: -0.8, z: 0.5 }, opposite: { x: -0.9, z: 3.3 }, pipe: { x: -3.3, z: -0.4 }, "back-row": { x: -3.5, z: 2.8 } },
  beach: { outside: { x: -1.2, z: -2.2 }, quick: { x: -1, z: -1.2 }, opposite: { x: -1.2, z: 2.2 }, pipe: { x: -2.6, z: -0.2 }, "back-row": { x: -2.8, z: 1.6 } },
};
const SET_APEX: Readonly<Record<SetChoice, number>> = { outside: 4.2, quick: 3.55, opposite: 4, pipe: 4.9, "back-row": 4.5 };
const SET_TECHNIQUE: Readonly<Record<SetChoice, string>> = { outside: "set-hand-high-outside", quick: "set-hand-quick", opposite: "set-hand-back", pipe: "set-hand-front", "back-row": "set-hand-front" };
const SETTER_POINT: Readonly<Record<Discipline, { x: number; z: number }>> = { indoor: { x: -0.8, z: 1.6 }, beach: { x: -1.1, z: 0.5 } };
const PASS_APEX = { perfect: 4.9, good: 4.6, poor: 4.3 } as const;
/** 🏖️ The beach passer is also the hitter and runs a long approach: the pass goes higher. */
const PASS_LIFT_M: Readonly<Record<Discipline, number>> = { indoor: 0, beach: 0.9 };
const DIG_APEX: Readonly<Record<Discipline, number>> = { indoor: 5.1, beach: 5.6 };
const MISS_M = 0.35;
const REACH_RUN_M = 0.5;
const SERVE_SETTLE_S = 0.25;

const clampCourt = (d: Discipline, p: V, margin = 0.3): V => {
  const c = linesOf(d);
  return { x: Math.min(-0.9, Math.max(-c.halfLength + margin, p.x)), y: p.y, z: Math.min(c.halfWidth - margin, Math.max(-c.halfWidth + margin, p.z)) };
};

/** 🧱️ Block positions on the net line, preserving the original lead contact and spacing its partner inside the antenna. */
export const blockSlots = (centre: number, halfWidth: number, count: number): number[] => {
  if (count < 2) return count ? [centre] : [];
  const lead = centre - 0.28;
  return [lead, lead + (lead + 1.05 <= halfWidth ? 1.05 : -1.05)];
};

/** 🧱️ The front-row roles of a team (indoor) in the order of preference for blocking: not the setter, then by closeness to `z` (world). */
const blockersFor = (state: MatchState, team: Team, zWorld: number, count: number, avoid: readonly Role[]): Role[] => {
  if (state.discipline === "beach") return [];
  const zones = zonesOf(state, team);
  const net = slots(state, team, "base-defense");
  const front = (Object.keys(zones) as RoleId[]).filter((r) => [2, 3, 4].includes(zones[r]!));
  const rank = (r: RoleId): number => (r === "S" ? 1000 : 0) + (avoid.includes(r as Role) ? 500 : 0) + Math.abs(toWorld(team, net[r] ?? { x: 0, y: 0, z: 0 }).z - zWorld);
  return front.sort((a, b) => rank(a) - rank(b)).slice(0, count) as Role[];
};

/** 🎯️ The hitter a set choice asks for (indoor: front outside, front middle, opposite, back-row outside, back-row opposite or outside; beach: the player who passed). */
const chooseHitter = (state: MatchState, X: Team, choice: SetChoice, passer: Role | undefined, exclude: readonly Role[] = []): Role | undefined => {
  const strict = chooseHitterOf(state, X, choice, passer, exclude);
  return strict ?? (exclude.length > 0 ? chooseHitterOf(state, X, choice, passer, []) : undefined);
};

const chooseHitterOf = (state: MatchState, X: Team, choice: SetChoice, passer: Role | undefined, exclude: readonly Role[]): Role | undefined => {
  if (state.discipline === "beach") return passer ?? (rolesOnCourt(state, X)[0] as Role);
  const onX = rolesOnCourt(state, X);
  const zonesX = zonesOf(state, X);
  const roles = systemById(state.system).roles;
  const backRow = (r: RoleId): boolean => [1, 5, 6].includes(zonesX[r] ?? 0);
  const pick = (kinds: readonly string[], row: "front" | "back" | "any"): Role | undefined =>
    onX.find((r) => !exclude.includes(r as Role) && kinds.includes(roles.find((q) => q.id === r)!.kind) && (row === "any" || (row === "back") === backRow(r))) as Role | undefined;
  if (choice === "outside") return pick(["outside"], "front");
  if (choice === "quick") return pick(["middle"], "front");
  if (choice === "opposite") return pick(["opposite"], "any");
  if (choice === "pipe") return pick(["outside"], "back");
  return (backRow("OPP") ? pick(["opposite"], "back") : undefined) ?? pick(["outside"], "back");
};

interface ArcIn {
  readonly X: Team;
  readonly Y: Team;
  readonly first: PlanStep;
  readonly quality: "perfect" | "good" | "poor";
  readonly choice: SetChoice;
  readonly outcome: "kill" | "blocked" | "dug" | "error";
  readonly beachBlocker?: Role;
  readonly avoid: readonly Role[];
  readonly avoidDigger?: Role;
  readonly exclude?: readonly Role[];
}

/** 🏁️ What an arc leaves behind: the dig that continues the rally, and who hit and who set. */
interface ArcOut {
  readonly dig?: { readonly step: PlanStep; readonly hitter: Role; readonly setter: Role };
  readonly hitter: Role;
  readonly setter: Role;
  readonly blockers: readonly Role[];
}

const NO_SPIN: V = { x: 0, y: 0, z: 0 };

/** 🤸️ A reach for a ball out of the player's range: a sprawl whose anchor ends `MISS_M` short of the landing point, with at most `REACH_RUN_M` of run before the clip (the clip dives 1.1 m itself): a ball further away is missed by more. */
const reach = (b: Builder, team: Team, role: Role, landingW: V, tLand: number, fromW: V): void => {
  const tech = "dig-sprawl";
  const p = toWorld(team, fromW);
  const q = toWorld(team, landingW);
  const len = Math.hypot(q.x - p.x, q.z - p.z) || 1;
  const forward = playedBy(tech, b.discipline).contract.contact!.forwardM;
  const travel = Math.min(REACH_RUN_M, Math.max(0, len - MISS_M - forward));
  const dx = (q.x - p.x) / len;
  const dz = (q.z - p.z) / len;
  const anchor: V = { x: p.x + dx * (travel + forward), y: reachOf(tech, b.discipline), z: p.z + dz * (travel + forward) };
  b.attempts.push({ team, role, technique: tech, t: tLand - 0.02, at: toWorld(team, anchor), facingRad: yawWorld(team, Math.atan2(dz, dx)) });
};

/** 🎯️ Plans set, attack, block and the dig of the defence for team `X` after its first contact. */
const arc = (state: MatchState, b: Builder, a: ArcIn): ArcOut => {
  const { X, Y, first } = a;
  const d = b.discipline;
  const beach = d === "beach";
  const court = courtOf(d, b.netHeightM);
  const radius = envOf(d).ball.radiusM;
  const dirY = Y === "home" ? -1 : 1;
  const onX = rolesOnCourt(state, X);
  const zonesX = zonesOf(state, X);
  const rng = b.rng;
  const setterRole: Role = beach ? ((onX.find((r) => r !== first.role) ?? "P2") as Role) : "S";
  const backRow = (r: RoleId): boolean => [1, 5, 6].includes(zonesX[r] ?? 0);
  let choice = a.choice;
  let hitter = chooseHitter(state, X, choice, beach ? first.role : undefined, a.exclude);
  if (!hitter) {
    choice = "outside";
    hitter = chooseHitter(state, X, choice, undefined, a.exclude)!;
  }
  const hitterBack = !beach && backRow(hitter);
  const point: { x: number; z: number } = !beach && choice === "opposite" && hitterBack ? { x: -3.5, z: 3.1 } : { ...ATTACK_POINTS[d][choice] };
  const attackTech = beach
    ? a.outcome === "kill" || a.outcome === "dug" ? "attack-cut-shot" : a.outcome === "error" ? "attack-roll-shot" : "attack-spike-cross"
    : a.outcome === "kill" || a.outcome === "dug" ? "attack-spike-line" : "attack-spike-cross";
  const attackAt: V = { x: point.x, y: reachOf(attackTech, d), z: point.z };
  const attackW = toWorld(X, attackAt);
  const sgn = Math.abs(attackW.z) > 1 ? Math.sign(attackW.z) : rng() < 0.5 ? -1 : 1;
  const defendersW = Object.entries(slots(state, Y, "base-defense")).map(([role, p]) => ({ role: role as Role, p: toWorld(Y, p!) }));

  let landingW: V = { x: 0, y: 0, z: 0 };
  let digger: Role | undefined;
  let diggerAnchorW: V | undefined;
  let diggerYawW: number | undefined;
  let diggerMirror = false;
  const touch = a.outcome === "blocked";
  if (a.outcome === "kill") {
    const cands: V[] = [];
    for (const x of beach ? [3, 4.5, 6] : [3, 4.5, 6, 7.5]) for (const z of [-3.2, -1.6, 0, 1.6, 3.2]) cands.push({ x: dirY * x, y: radius, z: beach ? z * 0.85 : z });
    const score = (c: V): number => Math.min(...defendersW.map((q) => Math.hypot(q.p.x - c.x, q.p.z - c.z))) + (Math.sign(c.z) === sgn ? 0.6 : 0) + rng() * 0.2;
    landingW = cands.reduce((best, c) => (score(c) > score(best) ? c : best));
  } else if (a.outcome === "error") {
    landingW = rng() < 0.5 ? { x: dirY * (court.halfLength + 1.3), y: radius, z: attackW.z * 0.4 } : { x: dirY * 4.5, y: radius, z: sgn * (court.halfWidth + 1.2) };
  } else if (a.outcome === "dug") {
    const spot: V = { x: dirY * 6.2, y: 0, z: sgn * (court.halfWidth - 0.7) };
    const eligible = defendersW.filter((q) => (beach ? q.role !== a.beachBlocker : q.role !== "S" && q.role !== a.avoidDigger && Math.abs(q.p.x) > 3.5));
    const near = eligible.reduce((best, q) => (Math.hypot(q.p.x - spot.x, q.p.z - spot.z) < Math.hypot(best.p.x - spot.x, best.p.z - spot.z) ? q : best));
    digger = near.role;
    const dig = playedBy("dig", d).contract;
    diggerYawW = yawWorld(Y, yawTo(toWorld(Y, near.p), toWorld(Y, attackW)));
    const reaches = [false, true].filter((m) => m === false || mirrorable(dig)).map((m) => ({ m, at: contactAt(near.p, diggerYawW!, dig, m) }));
    const best = reaches.reduce((x, y) => (Math.hypot(y.at.x - spot.x, y.at.z - spot.z) < Math.hypot(x.at.x - spot.x, x.at.z - spot.z) ? y : x));
    diggerAnchorW = best.at;
    diggerMirror = best.m;
    landingW = diggerAnchorW;
  }

  const crossZ = touch ? attackW.z : attackW.z + (landingW.z - attackW.z) * (Math.abs(attackW.x) / Math.max(0.5, Math.abs(landingW.x - attackW.x)));
  const gapDir = Math.abs(crossZ) > 0.8 ? -Math.sign(crossZ) : 1;
  const blockZ = touch ? crossZ : crossZ + gapDir * 1.5;
  let blockRoles: Role[] = beach ? (a.beachBlocker ? [a.beachBlocker] : []) : blockersFor(state, Y, crossZ, 2, a.avoid);
  const baseZ = (r: Role): number => toWorld(Y, slots(state, Y, "base-defense")[r] ?? NO_SPIN).z;
  blockRoles = blockRoles.sort((p, q) => baseZ(p) - baseZ(q));
  const blockSlotZ = blockSlots(blockZ, court.halfWidth, blockRoles.length);

  const place = ((): V => {
    const s = SETTER_POINT[d];
    const target: V = { x: s.x, y: 0, z: s.z };
    if (a.quality === "perfect") return target;
    if (a.quality === "good") return clampCourt(d, add(target, jitter(rng, 1)), 0.5);
    return clampCourt(d, { x: target.x - 2.6 - rng() * 0.8, y: 0, z: target.z + (rng() - 0.5) * 3 }, 0.5);
  })();
  const setTech = beach && !technique(SET_TECHNIQUE[choice]).discipline.includes("beach") ? "set-hand-front" : SET_TECHNIQUE[choice];
  const setYaw = yawTo(place, { x: point.x, y: 0, z: point.z }) + (setTech === "set-hand-back" ? Math.PI : 0);
  const setAt: V = { x: place.x, y: reachOf(setTech, d), z: place.z };

  const t2 = ballistic(first.at.y, setAt.y, first.kind === "dig" ? DIG_APEX[d] : PASS_APEX[a.quality] + PASS_LIFT_M[d]);
  const setIdx = b.steps.length;
  const toSet = b.fly(first, toWorld(X, setAt), t2, spinOf(first.technique, X), setIdx);
  const setStep = b.step("set", X, setterRole, setTech, first.t + toSet.flightS, toWorld(X, setAt), yawWorld(X, setYaw));

  const hitTarget = touch ? { x: -dirY * 0.1, y: 0, z: crossZ } : landingW;
  const attackYaw = yawTo({ x: point.x, y: 0, z: point.z }, toWorld(X, hitTarget));
  const attackIdx = b.steps.length;
  const toAttack = b.fly(setStep, toWorld(X, attackAt), ballistic(setAt.y, attackAt.y, SET_APEX[choice]), NO_SPIN, attackIdx);
  const attackStep = b.step("attack", X, hitter, attackTech, setStep.t + toAttack.flightS, attackW, yawWorld(X, attackYaw));
  const spin = spinOf(attackTech, X);
  const speed = nominalLaunch(attackTech).speed;
  const blockFacing = yawWorld(Y, 0);
  const blockTech = beach ? "block-single-read" : "block-double-read";
  const blockAnchorFor = (z: number): V => ({ x: -dirY * 0.1, y: reachOf(blockTech, d), z });

  if (touch) {
    const anchor = blockAnchorFor(blockSlotZ[0]!);
    const roleTouch = blockRoles[0]!;
    const stepIdx = b.steps.length;
    const f = b.fly(attackStep, anchor, Math.hypot(anchor.x - attackStep.at.x, anchor.z - attackStep.at.z) / (0.85 * speed), spin, stepIdx, 0.06);
    const tBlock = attackStep.t + f.flightS;
    const blockStep = b.step("block", Y, roleTouch, blockTech, tBlock, anchor, blockFacing);
    blockRoles.forEach((role, i) => b.blocks.push({ team: Y, role, technique: blockTech, t: tBlock, at: blockAnchorFor(blockSlotZ[i]!), facingRad: blockFacing }));
    b.fly(blockStep, { x: -dirY * (2 + rng() * 0.8), y: radius, z: crossZ * 0.8 }, 0.5, NO_SPIN, undefined, 0.3);
    return { hitter, setter: setterRole, blockers: blockRoles };
  }

  const toLandingS = Math.hypot(landingW.x - attackStep.at.x, landingW.z - attackStep.at.z) / (0.85 * speed);
  const af = b.fly(attackStep, landingW, Math.max(0.28, toLandingS), spin, a.outcome === "dug" ? b.steps.length : undefined);
  const cross = b.crossings[b.crossings.length - 1];
  const tCross = cross ? cross.t : attackStep.t + af.flightS * 0.5;
  blockRoles.forEach((role, i) => b.blocks.push({ team: Y, role, technique: blockTech, t: tCross, at: blockAnchorFor(blockSlotZ[i]!), facingRad: blockFacing }));
  if (a.outcome === "dug") {
    const dig = b.step("dig", Y, digger!, "dig", attackStep.t + af.flightS, diggerAnchorW!, diggerYawW!, diggerMirror);
    return { dig: { step: dig, hitter: digger!, setter: beach ? blockRoles[0]! : "S" }, hitter, setter: setterRole, blockers: blockRoles };
  }
  if (a.outcome === "kill") {
    const chaser = defendersW.filter((q) => !blockRoles.includes(q.role) && Math.abs(q.p.x) > 2.5).reduce<{ role: Role; p: V } | undefined>(
      (best, q) => (!best || Math.hypot(q.p.x - landingW.x, q.p.z - landingW.z) < Math.hypot(best.p.x - landingW.x, best.p.z - landingW.z) ? q : best), undefined);
    if (chaser) reach(b, Y, chaser.role, landingW, attackStep.t + af.flightS, chaser.p);
  }
  return { hitter, setter: setterRole, blockers: blockRoles };
};

/** 🗺️ The plan of the next rally of `state` for `choices` (resolved by {@link resolveChoices} first). */
export const planRally = (state: MatchState, rawChoices: RallyChoices): { readonly plan: RallyPlan; readonly choices: RallyChoices } => {
  if (!state.started || state.winner) throw new RangeError("no match in progress");
  const choices = resolveChoices(state, rawChoices);
  const d = state.discipline;
  const A = state.serving;
  const B = other(A);
  const beach = d === "beach";
  const rng = rngOf(state);
  const b = new Builder(d, state.netHeightM, rng);
  const court = courtOf(d, state.netHeightM);
  const server = serverRole(state, A) as Role;
  const tech = choices.serveTechnique!;
  const played = playedBy(tech, d);
  const serveClip = played.contract;
  const jump = serveClip.takeoffS !== undefined;
  const startS = slots(state, A, "serve")[server]!;
  const hipBeforeHit = travelAt(serveClip, jump ? serveClip.takeoffS! : serveClip.contactS!).forwardM;
  const serveRoot: V = { x: Math.min(startS.x, -court.halfLength - 0.35 - hipBeforeHit), y: 0, z: startS.z };
  const leadInS = Math.max(LEAD_IN_S, minTime(Math.hypot(serveRoot.x - startS.x, serveRoot.z - startS.z), 0, 0) + SERVE_SETTLE_S);
  const tServe = leadInS + serveClip.contactS!;
  const serveApprox = toWorld(A, { x: serveRoot.x + serveClip.contact!.forwardM, y: serveClip.contact!.heightM, z: serveRoot.z });
  const recvSlots = slots(state, B, "receive");
  const kinds = systemById(state.system).roles;
  const outcome = choices.attackOutcome;
  const passers = (Object.keys(recvSlots) as RoleId[]).filter((r) => beach || ["outside", "libero"].includes(kinds.find((q) => q.id === r)!.kind));
  const hitterAhead = beach || outcome === "ace" || outcome === "serve-error" ? undefined : chooseHitter(state, B, choices.setChoice!, undefined);
  const free = passers.filter((r) => r !== hitterAhead);
  const pool = free.length ? free : passers;
  const passer = pool[Math.floor(rng() * pool.length)]! as Role;
  const rp = recvSlots[passer]!;
  const reachAllowance = outcome === "ace" ? 0.4 : 0.6;
  const rootB = clampCourt(d, add(rp, jitter(rng, reachAllowance)), 0.4);
  const yawB = yawTo(rootB, toWorld(B, serveApprox));
  const recvTech = "pass-forearm";
  const recvAnchorLocal = contactAnchor(rootB, yawB, recvTech, d);
  const recvAnchorW = toWorld(B, recvAnchorLocal);
  const serveYaw = yawTo(serveRoot, toWorld(A, recvAnchorW));
  const serveAtLocal = contactAnchor(serveRoot, serveYaw + played.turnRad, tech, d);
  const serveStep = b.step("serve", A, server, tech, tServe, toWorld(A, serveAtLocal), yawWorld(A, serveYaw));
  const speed = nominalLaunch(tech).speed;
  const serveSpin = spinOf(tech, A);
  const serveT = (to: V): number => Math.max(1.0, Math.hypot(to.x - serveStep.at.x, to.z - serveStep.at.z) / (0.85 * speed));
  const ground = envOf(d).ball.radiusM;
  const winner: Team = choices.winner === "us" ? "home" : "away";
  let landing: PlanLanding;

  if (outcome === "serve-error") {
    const to: V = toWorld(B, { x: -court.halfLength - 1 - rng() * 0.8, y: ground, z: (rng() - 0.5) * 2 * (court.halfWidth - 1) });
    const f = b.fly(serveStep, to, serveT(to), serveSpin, undefined);
    landing = { t: serveStep.t + f.flightS, position: to, side: B, inBounds: false };
  } else if (outcome === "ace") {
    const lateral = rng() < 0.5 ? -1 : 1;
    const side = Math.abs(recvAnchorLocal.z + lateral * 1.5) <= court.halfWidth - 0.3 ? lateral : -lateral;
    const toLocalPoint: V = { x: recvAnchorLocal.x, y: ground, z: recvAnchorLocal.z + side * 1.5 };
    const to = toWorld(B, toLocalPoint);
    const f = b.fly(serveStep, to, serveT(to) + 0.1, serveSpin, undefined);
    const tLand = serveStep.t + f.flightS;
    reach(b, B, passer, to, tLand, toWorld(B, rootB));
    landing = { t: tLand, position: to, side: B, inBounds: true };
  } else {
    const firstIdx = b.steps.length;
    const f = b.fly(serveStep, recvAnchorW, serveT(recvAnchorW), serveSpin, firstIdx);
    const recvStep = b.step("receive", B, passer, recvTech, serveStep.t + f.flightS, recvAnchorW, yawWorld(B, yawB));
    const counterChoice: SetChoice = beach ? "outside" : (["outside", "opposite", "pipe"] as const)[Math.floor(rng() * 3)]!;
    const first = arc(state, b, { X: B, Y: A, first: recvStep, quality: choices.receptionQuality!, choice: choices.setChoice!, outcome: outcome as never, beachBlocker: beach ? (other2(server) as Role) : undefined, avoid: [], ...(beach ? {} : { avoidDigger: chooseHitter(state, A, counterChoice, undefined) }) });
    if (first.dig) {
      const winnerX2: boolean = winner === A;
      const avoid = [first.hitter, "S" as Role];
      const exclude = [...first.blockers, first.dig.hitter];
      const counter = beach ? counterChoice : ([counterChoice, ...(["outside", "opposite", "pipe"] as const).filter((c) => c !== counterChoice)].find((c) => chooseHitterOf(state, A, c, undefined, exclude) !== undefined) ?? counterChoice);
      arc(state, b, { X: A, Y: B, first: first.dig.step, quality: "good", choice: counter, outcome: winnerX2 ? "kill" : "error", beachBlocker: beach ? first.setter : undefined, avoid, exclude });
    }
    const last = b.flights[b.flights.length - 1]!;
    landing = { t: last.t0 + last.flightS, position: last.to, side: sideOf(last.to.x), inBounds: inBounds(d, last.to) };
  }
  const t = landing.t;
  const plan: RallyPlan = { discipline: d, serving: A, receiving: B, server, winner, leadInS, steps: b.steps, flights: b.flights, attempts: b.attempts, blocks: b.blocks, crossings: b.crossings, landing, durationS: t };
  return { plan, choices };
};

type PlanLanding = RallyPlan["landing"];

const other2 = (server: Role): Role => (server === "P1" ? "P2" : "P1");

/** 📏️ Whether a floor point is inside the lines (the lines count as in). */
export const inBounds = (d: Discipline, p: V): boolean => {
  const c = linesOf(d);
  return Math.abs(p.x) <= c.halfLength + 0.025 && Math.abs(p.z) <= c.halfWidth + 0.025;
};
