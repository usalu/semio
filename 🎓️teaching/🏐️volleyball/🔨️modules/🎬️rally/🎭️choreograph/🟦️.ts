/** 🎭️ The choreographer: a rally plan becomes the Timeline every renderer draws, with all players moving every frame, the ball attached to the contact anchor at every contact, and the transition to the start formation of the next rally.
 *
 * What it does with the plan: each contact becomes an act of one player: the clip the technique plays (its contract is derived from the staffage asset, see `../📋️clips/🟦️.ts`), started so that its contact time falls on the contact, with its court point at the place that puts the contact anchor under the ball and the player standing there at rest when the clip starts. During the clip the figure is at the court point plus the clip's own pelvis travel (the run-up of a spike or jump serve is inside the clip, planted feet stay planted); a one-sided clip (a dig) is mirrored when the plan says so, an alias clip is turned about as its alias says. Blocks and misses are acts without the ball; everybody else follows the formation flow (serve or receive formation, base defence or transition and attack slots from the rotation catalog) with the speed and acceleration limits of {@link Mover}. The ball is held in the server's hand (on the release anchor of the serve clip), tossed ballistically from the release, then flies the solved flights of the plan sampled at 60 Hz with Hermite velocities; two keys at a contact time mark the hit. After the point the winners celebrate and all players walk to the start formation of the next rally (the rotation visible as the walk of every player to the next zone), the ball reappears in the next server's hand; a side switch is a walk around the net post.
 * Determinism: the timeline is a function of the state, the plan and the seed (the seed only varies stance clip phases); the ball flights come from the plan's seeds. Facing is toward the ball (turn rate limited), locked to the act while an act is played.
 *
 * @see ../🗺️plan/🟦️.ts — the plan this realises
 * @see ../🏃️motion/🟦️.ts — kinematics
 * @see ../📋️clips/🟦️.ts — clip timing, contact anchors and travel
 * @see ../../../🧬️schema/🎬️timeline/🟦️.ts — the output */
import type { Arrow, BallKey, Caption, Marker, PlayerKey, PlayerTrack, Timeline } from "../../../🧬️schema/🎬️timeline/🟦️.ts";
import { TIMELINE_SCHEMA } from "../../../🧬️schema/🎬️timeline/🟦️.ts";
import type { Discipline, PlanFlight, RallyPlan, Role, Team } from "../../../🧬️schema/🎬️match/🟦️.ts";
import { sampleBall, type BallState } from "../../🏐️ball/🟦️.ts";
import { ballPositionAt } from "../../🎞️snapshot/🟦️.ts";
import { systemById, type RoleId } from "../../🔄️rotation/🟦️.ts";
import { GRAVITY, seededRandom, type Vec3 } from "../../📐️units/🟦️.ts";
import { contractOf, courtFor, holdAt, locomotionOf, offsetOf, playedBy, playedS, positionAt, type ClipContract, type Played } from "../📋️clips/🟦️.ts";
import { advance, pointBodies, serverRole, type MatchState } from "../🧭️match/🟦️.ts";
import { NET_POST_Z, STANCE_BLEND_S, passingLanes } from "../🏃️motion/🛤️lanes/🟦️.ts";
import { LIMITS, Mover, minTime } from "../🏃️motion/🟦️.ts";
import { courtOf, envOf, realise, slots, toWorld, yawWorld } from "../🗺️plan/🟦️.ts";

/** ⏳️ Progress and cancellation of a choreography. */
export interface ChoreographyControl {
  readonly signal?: AbortSignal;
  readonly progress?: (fraction: number, label: string) => void;
}

/** 🩺️ What the choreographer measured about its own work: the seconds each player arrived late at a goal (all zero for a feasible plan) and the contact times of every act. */
export interface Diagnostics {
  readonly lateness: Readonly<Record<string, number>>;
  readonly contacts: readonly { readonly id: string; readonly technique: string; readonly t: number; readonly ball: boolean }[];
  readonly transitionStartS: number;
  readonly rallyEndS: number;
}

const FPS = 30;
const BALL_HZ = 60;
const HAND_Y = 1.15;
const HAND_FORWARD = 0.3;
const TURN_RATE = 9;
const LOCK_S = 0.45;
const SETTLE_S = 0.04;
const DEPART_MARGIN_S = 0.1;
const ARRIVE_GRACE_S = 0.35;
const HOLD_MIN_S = 0.3;
const HOLD_BLEND_S = 0.3;
/** 🚶️ Minimum speed for a locomotion clip, in metres per second. */
const MOVING_MPS = 0.35;
const DEPART_S = 1.2;
const TRANSITION_S = 5;
const SWITCH_TRANSITION_S = 14;
const CELEBRATE_AT_S = 0.4;
const BALL_REST_S = 1.2;
const NUMBERS: Readonly<Record<string, number>> = { S: 1, OPP: 9, OH1: 4, OH2: 5, MB1: 3, MB2: 6, L: 8, P1: 1, P2: 2 };

interface Act {
  readonly technique: string;
  readonly played: Played;
  readonly c: ClipContract;
  readonly mirror: boolean;
  readonly tContact: number;
  readonly clipStart: number;
  readonly clipEnd: number;
  readonly court: Vec3;
  readonly facing: number;
  readonly ball: boolean;
  readonly arrive: number;
  readonly lockFrom: number;
}

interface Goal {
  readonly t: number;
  readonly pos: Vec3;
  readonly options?: { readonly via?: readonly Vec3[]; readonly vmax?: number };
}

interface Extra {
  readonly t0: number;
  readonly t1: number;
  readonly clip: string;
}

interface Actor {
  readonly id: string;
  readonly team: Team;
  readonly role: Role;
  readonly start: Vec3;
  readonly mover: Mover;
  readonly acts: Act[];
  readonly goals: Goal[];
  readonly extras: Extra[];
  onCourt: boolean;
}

/** 🚶️ The waypoints of a walk around the net post on the side of the sideline the player is nearest to, with room for rounded turns and an opposing traveler. */
const walkAround = (from: Vec3, to: Vec3): Vec3[] => {
  const z = (from.z >= 0 ? 1 : -1) * (NET_POST_Z + 1.7);
  const approach = (p: Vec3): Vec3 => ({ x: Math.sign(p.x) * Math.max(Math.abs(p.x), 2.4), y: 0, z });
  return [approach(from), approach(to)];
};

const unit = (a: Vec3, b: Vec3): Vec3 => {
  const d = Math.hypot(b.x - a.x, b.z - a.z);
  return d < 1e-9 ? { x: 0, y: 0, z: 0 } : { x: (b.x - a.x) / d, y: 0, z: (b.z - a.z) / d };
};

const angleDiff = (from: number, to: number): number => {
  const d = (to - from) % (2 * Math.PI);
  return d > Math.PI ? d - 2 * Math.PI : d < -Math.PI ? d + 2 * Math.PI : d;
};

const makeAct = (discipline: Discipline, techniqueId: string, tContact: number, at: Vec3, planFacing: number, ball: boolean, mirror = false): Act => {
  const played = playedBy(techniqueId, discipline), c = played.contract;
  const facing = planFacing + played.turnRad;
  const clipStart = tContact - c.contactS!;
  return { technique: techniqueId, played, c, mirror, tContact, clipStart, clipEnd: clipStart + playedS(c), court: courtFor(at, facing, c, mirror), facing, ball, arrive: clipStart - SETTLE_S, lockFrom: clipStart - LOCK_S };
};

/** 🏐️ Approach and coverage targets for players without the set or attack contact. */
export const attackSupportSlots = (state: MatchState, team: Team, setter: Role, hitter: Role, passer?: Role): Partial<Record<RoleId, Vec3>> => {
  const targets = slots(state, team, "transition", passer);
  delete targets[setter];
  delete targets[hitter];
  return targets;
};

/** 🎬️ The timeline of a rally plus the measurements of the choreographer; see {@link choreograph}. */
export const choreographDetailed = (state: MatchState, plan: RallyPlan, seed: number, control: ChoreographyControl = {}): { readonly timeline: Timeline; readonly diagnostics: Diagnostics } => {
  const report = (f: number, label: string): void => control.progress?.(Math.min(1, Math.max(0, f)), label);
  const check = (): void => control.signal?.throwIfAborted();
  const d = plan.discipline;
  const system = systemById(state.system);
  const court = courtOf(d, state.netHeightM);
  const A = plan.serving;
  const B = plan.receiving;
  const roleIds = system.roles.map((r) => r.id as Role);
  const tL = plan.landing.t;
  const bodies = pointBodies(state, plan.winner, state.rally + 1);
  const next = advance(state, bodies);
  const switched = bodies.some((b) => b.type === "SidesSwitched");
  const over = next.winner !== null;
  const recStep = plan.steps.find((s) => s.kind === "receive");
  const digStep = plan.steps.find((s) => s.kind === "dig");
  const passerOf = (team: Team): Role | undefined => (team === B ? recStep?.role : digStep?.team === A ? digStep.role : undefined) as Role | undefined;
  const phaseSlots = (team: Team, phase: "base-defense" | "transition" | "attack") => slots(state, team, phase, d === "beach" ? passerOf(team) : undefined);
  const bench = (team: Team): Vec3 => toWorld(team, { x: -5.5, y: 0, z: court.halfWidth + 1.3 });

  report(0, "players");
  const startFor = (s: MatchState, team: Team): Partial<Record<RoleId, Vec3>> => slots(s, team, team === s.serving ? "serve" : "receive");
  const actors: Actor[] = [];
  for (const team of ["home", "away"] as const) {
    const start = startFor(state, team);
    for (const role of roleIds) {
      const local = start[role];
      const pos = local ? toWorld(team, local) : bench(team);
      actors.push({ id: `${team}-${role.toLowerCase()}`, team, role, start: pos, mover: new Mover(pos), acts: [], goals: [], extras: [], onCourt: local !== undefined });
    }
  }
  const actor = (team: Team, role: Role): Actor => actors.find((a) => a.team === team && a.role === role)!;
  const goalW = (a: Actor, localOrWorld: Vec3 | undefined, t: number, options?: Goal["options"]): void => {
    if (localOrWorld) a.goals.push({ t, pos: localOrWorld, ...(options ? { options } : {}) });
  };
  const goalLocal = (team: Team, role: Role, local: Vec3 | undefined, t: number): void => {
    if (local) goalW(actor(team, role), toWorld(team, local), t);
  };

  const steps = plan.steps;
  const attacks = steps.filter((s) => s.kind === "attack");
  const sets = steps.filter((s) => s.kind === "set");
  const serve = steps[0]!;
  for (const s of steps) actor(s.team, s.role).acts.push(makeAct(d, s.technique, s.t, s.at, s.facingRad, true, s.mirror === true));
  for (const at of plan.attempts) actor(at.team, at.role).acts.push(makeAct(d, at.technique, at.t, at.at, at.facingRad, false, at.mirror === true));
  for (const b of plan.blocks) if (!steps.some((s) => s.kind === "block" && s.team === b.team && s.role === b.role && Math.abs(s.t - b.t) < 1e-6)) actor(b.team, b.role).acts.push(makeAct(d, b.technique, b.t, b.at, b.facingRad, false, b.mirror === true));

  const atk1 = attacks[0];
  const tD1 = atk1 ? atk1.t - 0.7 : tL;
  const onCourt = (team: Team): Actor[] => actors.filter((a) => a.team === team && a.onCourt);
  if (atk1) {
    const defense = phaseSlots(A, "base-defense");
    for (const a of onCourt(A)) if (!a.acts.some((x) => x.technique.startsWith("block"))) goalLocal(A, a.role, defense[a.role], tD1);
    const setterB = sets[0]!.role;
    const hitterB = atk1.role;
    const attack = attackSupportSlots(state, B, setterB, hitterB, passerOf(B));
    for (const a of onCourt(B)) {
      goalLocal(B, a.role, attack[a.role], atk1.t - 0.3);
    }
  }
  if (digStep && attacks[1]) {
    const setter2 = sets[1]!.role, hitter2 = attacks[1].role;
    const attack = attackSupportSlots(state, A, setter2, hitter2, passerOf(A));
    const defense = phaseSlots(B, "base-defense");
    for (const a of onCourt(A)) {
      goalLocal(A, a.role, attack[a.role], attacks[1].t - 0.3);
    }
    for (const a of onCourt(B)) if (!a.acts.some((x) => x.technique.startsWith("block") && x.tContact > digStep.t)) goalLocal(B, a.role, defense[a.role], attacks[1].t - 0.7);
  }

  report(0.1, "movement");
  const tNext = tL + DEPART_S + (switched ? SWITCH_TRANSITION_S : TRANSITION_S);
  const arrows: Arrow[] = [];
  for (const a of actors) {
    check();
    const m = a.mover;
    if (a !== actors.find((x) => x.team === A && x.role === plan.server)) {
      const departs = a.acts.map((x) => x.arrive - minTime(Math.hypot(x.court.x - a.start.x, x.court.z - a.start.z), 0, 0) - DEPART_MARGIN_S);
      m.hold(Math.max(HOLD_MIN_S, Math.min(serve.t, ...departs)));
    }
    const entries: { key: number; goal?: Goal; act?: Act }[] = [...a.goals.map((goal) => ({ key: goal.t, goal })), ...a.acts.map((act) => ({ key: act.arrive, act }))];
    entries.sort((p, q) => p.key - q.key);
    for (const e of entries) {
      if (e.goal) {
        if (e.goal.t > m.time + 1e-6) m.goto(e.goal.pos, e.goal.t, e.goal.options);
        continue;
      }
      const act = e.act!;
      const path = (t: number): Vec3 => positionAt(act.court, act.facing, act.c, t - act.clipStart, act.mirror);
      const grace = act.c.travel ? ARRIVE_GRACE_S : 0;
      const arrival = Math.max(act.arrive, m.time + minTime(Math.hypot(act.court.x - m.position.x, act.court.z - m.position.z), m.speed, 0));
      m.lateness = Math.max(m.lateness, arrival - act.clipStart - grace);
      m.goto(act.court, arrival, act.c.travel ? { plus: (t) => { const q = path(Math.max(t, act.clipStart)), o = path(act.clipStart); return { x: q.x - o.x, y: 0, z: q.z - o.z }; } } : {});
      m.hold(act.clipStart);
      if (act.c.travel) {
        m.script(act.clipEnd, path, (t) => Math.hypot(path(t + 1e-3).x - path(t - 1e-3).x, path(t + 1e-3).z - path(t - 1e-3).z) / 2e-3);
        m.brake();
      } else m.hold(act.clipEnd);
    }
    report(0.1 + 0.5 * (actors.indexOf(a) + 1) / actors.length, "movement");
  }

  report(0.6, "ball");
  const server = actor(A, plan.server);
  const serveAct = server.acts.find((x) => x.tContact === serve.t && x.ball)!;
  const dirOf = (yaw: number): Vec3 => ({ x: Math.cos(yaw), y: 0, z: Math.sin(yaw) });
  const handAt = (t: number): Vec3 => {
    const p = server.mover.posAt(t);
    const f = dirOf(serveAct.facing);
    return { x: p.x + f.x * HAND_FORWARD, y: HAND_Y, z: p.z + f.z * HAND_FORWARD };
  };
  const tRelease = serveAct.clipStart + serveAct.c.releaseS!;
  const ballKeys: BallKey[] = [];
  const zero: Vec3 = { x: 0, y: 0, z: 0 };
  const pushBall = (t: number, s: BallState | { position: Vec3; velocity?: Vec3; angularVelocity: Vec3 }, visible = true): void => {
    ballKeys.push({ timeS: t, position: s.position, ...(s.velocity ? { velocity: s.velocity } : {}), angularVelocity: s.angularVelocity, ...(visible ? {} : { visible: false }) });
  };
  const heldAt = (t: number): Vec3 => {
    if (t <= serveAct.clipStart) return handAt(t);
    const w = Math.min(1, (t - serveAct.clipStart) / HOLD_BLEND_S), k = w * w * (3 - 2 * w), a = handAt(t), b = holdAt(serveAct.court, serveAct.facing, serveAct.c, t - serveAct.clipStart, serveAct.mirror);
    return { x: a.x + (b.x - a.x) * k, y: a.y + (b.y - a.y) * k, z: a.z + (b.z - a.z) * k };
  };
  for (let t = 0; t < tRelease; t += 1 / BALL_HZ) pushBall(t, { position: heldAt(t), angularVelocity: zero });
  const released = serveAct.c.release!, ro = offsetOf(released.forwardM, released.leftM, serveAct.facing, serveAct.mirror);
  const p0: Vec3 = { x: serveAct.court.x + ro.x, y: released.heightM, z: serveAct.court.z + ro.z };
  const T = serve.t - tRelease;
  const v0: Vec3 = { x: (serve.at.x - p0.x) / T, y: (serve.at.y - p0.y + 0.5 * GRAVITY * T * T) / T, z: (serve.at.z - p0.z) / T };
  for (let u = 0; u < T - 1e-9; u += 1 / BALL_HZ) pushBall(tRelease + u, { position: { x: p0.x + v0.x * u, y: p0.y + v0.y * u - 0.5 * GRAVITY * u * u, z: p0.z + v0.z * u }, velocity: { x: v0.x, y: v0.y - GRAVITY * u, z: v0.z }, angularVelocity: zero });
  const flightKeys = (f: PlanFlight, rest: number): void => {
    check();
    const r = realise(f, d, state.netHeightM, rest, control.signal);
    const duration = f.flightS + (f.toStep === undefined ? rest : 0);
    const start = sampleBall(r.trajectory, f.t0);
    pushBall(f.t0, { position: f.from, velocity: start.velocity, angularVelocity: start.angularVelocity });
    for (let u = 1 / BALL_HZ; u < duration - 1e-9; u += 1 / BALL_HZ) pushBall(f.t0 + u, sampleBall(r.trajectory, f.t0 + u));
    pushBall(f.t0 + duration, sampleBall(r.trajectory, f.t0 + duration));
  };
  plan.flights.forEach((f, i) => {
    flightKeys(f, i === plan.flights.length - 1 ? BALL_REST_S : 0);
    report(0.6 + 0.2 * (i + 1) / plan.flights.length, "ball");
  });
  const tHide = tL + BALL_REST_S + 0.1;
  const lastBall = ballKeys[ballKeys.length - 1]!;
  pushBall(tHide, { position: lastBall.position, angularVelocity: zero }, false);

  report(0.8, "transition");
  const nextActors = new Map<string, Vec3>();
  if (!over) {
    for (const a of actors) {
      const startNext = startFor(next, a.team)[a.role as RoleId];
      let target = startNext ? toWorld(a.team, startNext) : bench(a.team);
      if (switched) target = toWorld("away", target);
      nextActors.set(a.id, target);
      const m = a.mover;
      a.goals.push({ t: tNext, pos: target });
    }
  }
  for (const a of actors) {
    const m = a.mover;
    m.hold(tL + DEPART_S);
    const target = nextActors.get(a.id);
    if (target) {
      const opts = switched ? { via: walkAround(m.position, target), vmax: 2.5 } : undefined;
      m.goto(target, Math.max(tNext, m.time), opts);
    } else m.hold(tL + 3);
    if (a.onCourt && a.team === (plan.winner)) a.extras.push({ t0: tL + CELEBRATE_AT_S, t1: tL + CELEBRATE_AT_S + contractOf(d, "celebrate").durationS, clip: "celebrate" });
  }
  const end = over ? tL + 3 : tNext;

  if (!over) {
    const ns = next.serving;
    const srvRole = serverRole(next, ns) as Role;
    const final = nextActors.get(`${ns}-${srvRole.toLowerCase()}`)!;
    const faceNet = yawWorld(ns, 0);
    const hand = { x: final.x + Math.cos(faceNet) * HAND_FORWARD, y: HAND_Y, z: final.z + Math.sin(faceNet) * HAND_FORWARD };
    for (let t = tNext - 0.9; t <= tNext + 1e-9; t += 1 / BALL_HZ) pushBall(t, { position: hand, angularVelocity: zero });
  }

  report(0.9, "players");
  const times = new Set<number>();
  const frames = Math.ceil(end * FPS);
  for (let k = 0; k <= frames; k++) times.add(Math.min(end, k / FPS));
  times.add(end);
  const special: number[] = [];
  for (const a of actors) for (const act of a.acts) special.push(act.tContact, act.clipStart, act.clipEnd, act.lockFrom);
  for (const s of steps) special.push(s.t);
  special.push(tL, tNext, tHide);
  for (const t of special) if (t >= 0 && t <= end) times.add(Math.round(t * 1e6) / 1e6);
  const grid = [...times].sort((x, y) => x - y).filter((t, i, arr) => i === 0 || t - arr[i - 1]! > 1e-7);
  ballKeys.sort((p, q) => p.timeS - q.timeS);

  const routes = passingLanes(grid, actors, tL, switched, serve.t, check);
  const tracks: PlayerTrack[] = [];
  for (const [actorIndex, a] of actors.entries()) {
    check();
    const rng = seededRandom((seed ^ 0x51f15e ^ Math.imul(actorIndex + 1, 0x9e3779b1)) >>> 0);
    let yaw = yawWorld(a.team, 0);
    let loopClip = "ready-stance";
    let phase = rng() * 2;
    let prevT = grid[0]!;
    const keys: PlayerKey[] = [];
    const route = routes[actorIndex]!;
    for (const [index, t] of grid.entries()) {
      const pos = route[index]!;
      const act = a.acts.filter((x) => t >= x.lockFrom - 1e-9 && t < x.clipEnd - 1e-9).sort((p, q) => q.clipStart - p.clipStart)[0];
      const playing = a.acts.filter((x) => t >= x.clipStart - 1e-9 && t < x.clipEnd - 1e-9).sort((p, q) => q.clipStart - p.clipStart)[0];
      const extra = a.extras.find((x) => t >= x.t0 && t < x.t1);
      const ballKey = ballPositionAt(ballKeys, t);
      const hidden = t > tHide - 1e-9 && t < tNext - 0.9;
      let target = yawWorld(a.team, 0);
      if (act) target = act.facing;
      else if (!hidden) {
        const dx = ballKey.x - pos.x, dz = ballKey.z - pos.z;
        if (Math.hypot(dx, dz) > 0.5) target = Math.atan2(dz, dx);
        else target = yaw;
      }
      const limit = TURN_RATE * Math.max(0, t - prevT);
      const delta = angleDiff(yaw, target);
      yaw += Math.abs(delta) <= limit || (act && Math.abs(t - act.tContact) < 1e-9) ? delta : Math.sign(delta) * limit;
      if (act && Math.abs(t - act.tContact) < 1e-9) yaw = act.facing;
      const dt = Math.max(0, t - prevT);
      prevT = t;
      let clip: string;
      let clipTimeS: number;
      let mirror = false;
      let rate = 1;
      if (playing) {
        clip = playing.played.id;
        clipTimeS = t - playing.clipStart;
        mirror = playing.mirror;
      } else if (extra) {
        clip = extra.clip;
        clipTimeS = t - extra.t0;
      } else {
        const lo = Math.max(0, index - 1), hi = Math.min(grid.length - 1, index + 1);
        const ahead = route[hi]!, behind = route[lo]!, span = grid[hi]! - grid[lo]!;
        const vx = (ahead.x - behind.x) / span, vz = (ahead.z - behind.z) / span;
        const speed = Math.hypot(vx, vz);
        const gait = speed > MOVING_MPS ? locomotionOf(d, vx * Math.cos(yaw) + vz * Math.sin(yaw), vx * Math.sin(yaw) - vz * Math.cos(yaw)) : null;
        clip = gait?.clip ?? "ready-stance";
        if (clip !== loopClip) {
          loopClip = clip;
          phase = rng() * 0.5;
        }
        rate = gait?.rate ?? 1;
        phase += dt * rate;
        clipTimeS = phase;
      }
      keys.push({ timeS: t, position: { x: pos.x, y: 0, z: pos.z }, facingRad: yaw, clip, clipTimeS, ...(rate !== 1 ? { clipRate: rate } : {}), ...(mirror ? { mirror } : {}), ...(playing ? { blendS: 0.12 } : !playing && !extra ? { blendS: STANCE_BLEND_S } : {}) });
    }
    tracks.push({ id: a.id, team: a.team, role: a.role.toLowerCase(), number: NUMBERS[a.role]! + (a.team === "away" ? 10 : 0), keys });
  }

  const captions: Caption[] = [];
  for (const s of steps) captions.push({ timeS: s.t, key: `rally.${s.kind}`, args: { team: s.team, role: s.role.toLowerCase(), technique: s.technique } });
  captions.push({ timeS: tL, key: plan.landing.inBounds ? "rally.landed-in" : "rally.landed-out", args: { team: plan.landing.side } });
  captions.push({ timeS: tL + 0.4, key: "rally.point", args: { team: plan.winner } });
  for (const b of bodies) {
    if (b.type === "SideOut") captions.push({ timeS: tL + 0.8, key: "rally.side-out", args: { team: b.payload.team } });
    if (b.type === "Rotated") captions.push({ timeS: tL + DEPART_S, key: "rally.rotated", args: { team: b.payload.team, rotation: b.payload.rotation } });
    if (b.type === "SidesSwitched") captions.push({ timeS: tL + DEPART_S, key: "rally.sides-switched", args: { reason: b.payload.reason } });
    if (b.type === "SetWon") captions.push({ timeS: tL + 0.8, key: "rally.set-won", args: { team: b.payload.team } });
    if (b.type === "MatchWon") captions.push({ timeS: tL + 0.8, key: "rally.match-won", args: { team: b.payload.team } });
  }
  captions.sort((p, q) => p.timeS - q.timeS);

  const markers: Marker[] = [
    { id: "serve-spot", kind: "serve-spot", position: { x: server.start.x, y: 0, z: server.start.z }, playerId: server.id, fromS: 0, toS: serve.t },
    { id: "landing", kind: "landing", position: { ...plan.landing.position, y: 0 }, fromS: tL },
  ];
  const ours = actors.find((a) => a.team === "home" && a.role === state.ourRole);
  if (ours && !over) {
    const pts = routes[actors.indexOf(ours)]!.filter((_, i) => grid[i]! >= tL + DEPART_S && grid[i]! <= tNext).filter((_, i) => i % 6 === 0);
    if (pts.length >= 2) arrows.push({ id: "next-start", kind: "movement", points: pts, playerId: ours.id, fromS: tL + DEPART_S, toS: tNext });
    const nt = nextActors.get(ours.id);
    if (nt) markers.push({ id: "next-target", kind: "target", position: nt, playerId: ours.id, fromS: tL + DEPART_S, toS: tNext });
  }

  const lateness: Record<string, number> = {};
  for (const a of actors) lateness[a.id] = a.mover.lateness;
  const contacts = actors.flatMap((a) => a.acts.map((x) => ({ id: a.id, technique: x.technique, t: x.tContact, ball: x.ball })));
  report(1, "done");
  const timeline: Timeline = { schema: TIMELINE_SCHEMA, discipline: d, durationS: end, players: tracks, ball: { keys: ballKeys, radiusM: envOf(d).ball.radiusM }, markers, arrows, events: captions };
  return { timeline, diagnostics: { lateness, contacts, transitionStartS: tL + DEPART_S, rallyEndS: tL } };
};

/** 🎬️ The Timeline of one rally: `state` is the match state before the rally, `plan` the plan `decide` stored in `RallyStarted` (or {@link planRally}), `seed` varies only the idle clip phases. Honours the signal (throws its reason) and reports progress 0..1. */
export const choreograph = (state: MatchState, plan: RallyPlan, seed: number, control: ChoreographyControl = {}): Timeline => choreographDetailed(state, plan, seed, control).timeline;
