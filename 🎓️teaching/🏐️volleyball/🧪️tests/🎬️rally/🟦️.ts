/** 🎬️ Rally: the event-sourced match state machine equals the Python oracle on 60 seeded matches, `decide` and the store behave, and the choreography obeys its physical and rule invariants on seeded rallies (contacts on anchors, speed, acceleration, own half, legal start formations, net clearance, determinism, cancellation).
 * Oracle: `🐍️.py` (independent ring simulation; numpy and shapely recompute the choreography numbers from `🧫️fixtures/🎬️rally-choreo/🔣️.json`). Set `VOLLEYBALL_WRITE_FIXTURES=1` to rewrite the choreography dump.
 * @see ./🥒️.feature — the language-agnostic specification
 * @see ../../🧫️fixtures/🎬️rally/🔣️.json — the vectors */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { describe, expect, it } from "vitest";
import type { Command, MatchEvent, RallyChoices } from "../../🧬️schema/🎬️match/🟦️.ts";
import { timelineIssues, type Timeline } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import { ballPositionAt, sampleTimeline } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
import { contractOf } from "../../🔨️modules/🎬️rally/📋️clips/🟦️.ts";
import { BEACH_HALF, INDOOR_HALF, courtViolations, overlapViolations, serveViolations, systemById, type RoleId } from "../../🔨️modules/🔄️rotation/🟦️.ts";
import {
  DERIVED, INITIAL_STATE, advance, apply, choreograph, choreographDetailed, commandsOf, contactFromPosition, createMatchStore, decide, decodeHash, memoryLogStorage, planRally, playedBy, pointBodies, positionAt, project, projectPlayerView, reachOf, rolesOnCourt, scoreOf, serverRole, slots,
  localLogStorage, type MatchState,
} from "../../🔨️modules/🎬️rally/🟦️.ts";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (...p: string[]) => JSON.parse(readFileSync(resolve(root, ...p), "utf8"));
type Team = "home" | "away";
type Step = { winner: Team; events: string[]; state: { set: number; points: Record<Team, number>; sets: Record<Team, number>; serving: Team; rotation: Record<Team, number>; server: { team: Team; role: string }; switches: number; winner: Team | null; scores: Record<Team, number>[] } };
type Match = { id: string; discipline: "indoor" | "beach"; bestOf: 1 | 3 | 5; serving: Team; rotation: Record<Team, number>; steps: Step[] };
const fixture = read("🧫️fixtures", "🎬️rally", "🔣️.json") as { matches: Match[]; choreo?: { id: string; players: Record<string, { maxSpeed: number; maxAccel: number; ownHalf: boolean }>; clearances: number[]; minimumPlayerDistance: number; shuffleDistance?: number }[] };

const startOf = (m: Match): Command => ({ type: "StartMatch", netHeight: "men", id: m.id, discipline: m.discipline, system: m.discipline === "indoor" ? "5-1" : "beach-2", ourRole: m.discipline === "indoor" ? "S" : "P1", startRotation: m.rotation.home as never, opponentRotation: m.rotation.away as never, serving: m.serving === "home" ? "us" : "them", bestOf: m.bestOf, seed: 7 });

describe("match state machine equals the oracle", () => {
  it("replays 60 seeded matches rally by rally: events, score, sets, rotations, server, switches, set scores", () => {
    expect(fixture.matches.length).toBeGreaterThanOrEqual(50);
    let rallies = 0;
    for (const m of fixture.matches) {
      let s = apply(INITIAL_STATE, startOf(m)).state;
      let switches = 0;
      m.steps.forEach((step, i) => {
        const bodies = pointBodies(s, step.winner, i + 1);
        s = advance(s, bodies);
        switches += bodies.filter((b) => b.type === "SidesSwitched").length;
        const ctx = `${m.id} rally ${i + 1}`;
        expect(bodies.map((b) => b.type), ctx).toEqual(step.events);
        const o = step.state;
        expect({ set: s.set, points: s.points, sets: s.sets, serving: s.serving, rotation: s.rotation, winner: s.winner, scores: s.scores }, ctx).toEqual({ set: o.set, points: o.points, sets: o.sets, serving: o.serving, rotation: o.rotation, winner: o.winner, scores: o.scores });
        expect(switches, ctx).toBe(o.switches);
        if (!s.winner) expect({ team: s.serving, role: serverRole(s, s.serving) }, ctx).toEqual(o.server);
        rallies++;
      });
    }
    expect(rallies).toBeGreaterThan(3000);
  });
  it("applies the FIVB rules on hand-written cases", () => {
    const run = (discipline: "indoor" | "beach", winners: Team[], bestOf: 1 | 3 | 5 = discipline === "indoor" ? 5 : 3) => {
      let s = apply(INITIAL_STATE, startOf({ id: "h", discipline, bestOf, serving: "home", rotation: { home: 1, away: 1 }, steps: [] })).state;
      winners.forEach((w, i) => (s = advance(s, pointBodies(s, w, i + 1))));
      return s;
    };
    expect(run("indoor", Array(24).fill("home")).sets.home).toBe(0);
    expect(run("indoor", Array(25).fill("home")).sets.home).toBe(1);
    const deuce = run("indoor", [...Array(24).fill("home"), ...Array(24).fill("away"), "home"], 5);
    expect(deuce.set).toBe(1);
    expect(run("indoor", [...Array(24).fill("home"), ...Array(24).fill("away"), "home", "home"], 5).sets.home).toBe(1);
    expect(run("beach", Array(21).fill("away"), 3).sets.away).toBe(1);
    expect(project(decide(INITIAL_STATE, startOf({ id: "x", discipline: "indoor", bestOf: 5, serving: "home", rotation: { home: 1, away: 1 }, steps: [] }))).rotation).toEqual({ home: 1, away: 1 });
  });
});

const outcomeWinner = (o: string, serving: Team, pick: Team): "us" | "them" => {
  const w: Team = o === "ace" || o === "blocked" || o === "error" ? serving : o === "kill" || o === "serve-error" ? (serving === "home" ? "away" : "home") : pick;
  return w === "home" ? "us" : "them";
};

describe("decide and the event contract", () => {
  const ajv = addFormats(new Ajv({ strict: false, allErrors: true }));
  const schema = read("🧬️schema", "🎬️match", "🔣️.json");
  ajv.addSchema(schema, "match");
  const valid = ajv.compile({ $ref: "match#/$defs/Event" });
  const validCommand = ajv.compile({ $ref: "match#/$defs/Command" });

  it("answers StartMatch and PlayRally with schema-valid, gap-free, versioned events", () => {
    const start: Command = { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "OH1", startRotation: 1, serving: "us", seed: 11 };
    expect(validCommand(start)).toBe(true);
    let s = INITIAL_STATE;
    const all: MatchEvent[] = [];
    const feed = (c: Command) => {
      expect(validCommand(c), JSON.stringify(validCommand.errors)).toBe(true);
      const r = apply(s, c);
      all.push(...r.events);
      s = r.state;
    };
    feed(start);
    for (const outcome of ["kill", "blocked", "dug", "error", "ace", "serve-error"] as const) feed({ type: "PlayRally", choices: { attackOutcome: outcome, winner: outcomeWinner(outcome, s.serving, "home") } });
    all.forEach((e, i) => {
      expect(e.seq).toBe(i + 1);
      expect(e.v).toBe(1);
      expect(valid(e), `${e.type} ${JSON.stringify(valid.errors)}`).toBe(true);
    });
    expect(new Set(all.map((e) => e.type))).toEqual(new Set(["MatchStarted", "RallyStarted", "ContactMade", "BallCrossedNet", "BallLanded", "PointAwarded", "SideOut", "Rotated"]));
    expect(project(all)).toEqual(s);
  });
  it("is pure: the same state and command give the same events", () => {
    const s = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "S", startRotation: 3, serving: "them", seed: 4 }).state;
    const c: Command = { type: "PlayRally", choices: { attackOutcome: "dug", winner: "them", setChoice: "pipe" } };
    expect(JSON.stringify(decide(s, c))).toBe(JSON.stringify(decide(s, c)));
  });
  it("rejects choices the rules do not allow", () => {
    const s = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: 1, serving: "us" }).state;
    expect(() => decide(s, { type: "PlayRally", choices: { attackOutcome: "ace", winner: "them" } })).toThrow(RangeError);
    expect(() => decide(s, { type: "PlayRally", choices: { attackOutcome: "kill", winner: "us" } })).toThrow(RangeError);
    expect(() => decide(s, { type: "PlayRally", choices: { attackOutcome: "ace", winner: "us", serveTechnique: "serve-jump-topspin" } })).toThrow(RangeError);
    expect(() => decide(INITIAL_STATE, { type: "PlayRally", choices: { attackOutcome: "ace", winner: "us" } })).toThrow(RangeError);
    expect(() => decide(s, { type: "StartMatch", netHeight: "men", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: 1, serving: "us" })).toThrow(RangeError);
  });
  it("orders the events of a rally in time and rotates on a side-out only", () => {
    let s = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "S", startRotation: 1, serving: "us", seed: 2 }).state;
    const a = apply(s, { type: "PlayRally", choices: { attackOutcome: "ace", winner: "us" } });
    expect(a.events.map((e) => e.type)).not.toContain("Rotated");
    expect(a.state.points).toEqual({ home: 1, away: 0 });
    s = a.state;
    const b = apply(s, { type: "PlayRally", choices: { attackOutcome: "serve-error", winner: "them" } });
    expect(b.events.map((e) => e.type)).toEqual(expect.arrayContaining(["SideOut", "Rotated"]));
    const times = b.events.filter((e) => e.type === "ContactMade" || e.type === "BallCrossedNet" || e.type === "BallLanded").map((e) => (e.payload as { t: number }).t);
    expect(times).toEqual([...times].sort((x, y) => x - y));
  });
  it("projects the player view of our role and the score", () => {
    const s = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "OH1", startRotation: 2, serving: "them" }).state;
    const v = projectPlayerView(s);
    expect(v.role).toBe("OH1");
    expect(v.phase).toBe("receive");
    expect(scoreOf(s).status).toBe("playing");
    expect(scoreOf(INITIAL_STATE).status).toBe("idle");
  });
});

describe("event log store", () => {
  const start: Command = { type: "StartMatch", netHeight: "men", id: "store", discipline: "indoor", system: "5-1", ourRole: "S", startRotation: 1, serving: "us", seed: 9 };
  const play = (s: MatchState, o: RallyChoices["attackOutcome"], pick: Team = "home"): Command => ({ type: "PlayRally", choices: { attackOutcome: o, winner: outcomeWinner(o, s.serving, pick) } });
  it("appends, persists, replays and undoes the last rally", () => {
    const storage = memoryLogStorage();
    const store = createMatchStore(storage, "k");
    store.dispatch(start);
    store.dispatch(play(store.state(), "ace"));
    const afterOne = store.state();
    store.dispatch(play(store.state(), "kill"));
    expect(store.state().rally).toBe(2);
    expect(storage.read("k").length).toBe(store.events().length);
    expect(createMatchStore(storage, "k").state()).toEqual(store.state());
    expect(store.undo()).toBe(true);
    expect(store.state()).toEqual(afterOne);
    expect(storage.read("k").length).toBe(store.events().length);
    expect(store.replay(1).rally).toBe(0);
    expect(store.undo()).toBe(true);
    expect(store.state().rally).toBe(0);
    expect(store.undo()).toBe(true);
    expect(store.state().started).toBe(false);
    expect(store.undo()).toBe(false);
  });
  it("round-trips through a URL hash with the identical log", () => {
    const a = createMatchStore(memoryLogStorage());
    a.dispatch(start);
    for (const o of ["kill", "blocked", "dug", "ace"] as const) a.dispatch(play(a.state(), o, "away"));
    const hash = a.hash();
    expect(hash.length).toBeLessThan(2000);
    expect(decodeHash(`#${hash}`).length).toBe(5);
    const b = createMatchStore(memoryLogStorage());
    b.load(`#${hash}`);
    expect(JSON.stringify(b.events())).toBe(JSON.stringify(a.events()));
    expect(commandsOf(b.events())).toEqual(commandsOf(a.events()));
    expect(decodeHash("#garbage")).toEqual([]);
  });
  it("notifies subscribers and survives a blocked localStorage", () => {
    const store = createMatchStore(localLogStorage({ getItem: () => { throw new Error("blocked"); }, setItem: () => { throw new Error("blocked"); }, removeItem: () => { throw new Error("blocked"); } }));
    let seen = 0;
    const off = store.subscribe(() => seen++);
    store.dispatch(start);
    off();
    store.dispatch(play(store.state(), "ace"));
    expect(seen).toBe(1);
    expect(store.state().rally).toBe(1);
  });
  it("persists to a Web Storage as lines", () => {
    const map = new Map<string, string>();
    const web = { getItem: (k: string) => map.get(k) ?? null, setItem: (k: string, v: string) => void map.set(k, v), removeItem: (k: string) => void map.delete(k) };
    const store = createMatchStore(localLogStorage(web), "w");
    store.dispatch(start);
    expect(createMatchStore(localLogStorage(web), "w").events().length).toBe(1);
    store.reset();
    expect(map.size).toBe(0);
  });
});

interface Case {
  id: string;
  state: MatchState;
  choices: RallyChoices;
  seed: number;
}
const cases = (): Case[] => {
  const out: Case[] = [];
  const outcomes = ["kill", "blocked", "dug", "error", "ace", "serve-error"] as const;
  const sets = ["outside", "quick", "opposite", "pipe", "back-row"] as const;
  const serves = ["serve-float", "serve-jump-float", "serve-topspin", "serve-jump-topspin", "serve-underhand"] as const;
  const quality = ["perfect", "good", "poor"] as const;
  for (let i = 0; i < 30; i++) {
    const rotation = ((i % 6) + 1) as never;
    const serving: "us" | "them" = i % 2 ? "us" : "them";
    const state = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "OH1", startRotation: rotation, opponentRotation: (((i * 5) % 6) + 1) as never, serving, seed: 100 + i }).state;
    const o = outcomes[i % outcomes.length]!;
    const choices: RallyChoices = { serveTechnique: serves[i % serves.length], receptionQuality: quality[i % 3], setChoice: sets[i % sets.length], attackOutcome: o, winner: outcomeWinner(o, state.serving, i % 4 < 2 ? "home" : "away") };
    out.push({ id: `indoor-${i}`, state, choices, seed: i });
  }
  const beachOutcomes = ["kill", "blocked", "dug", "error", "ace", "serve-error"] as const;
  for (let i = 0; i < 12; i++) {
    const state = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: ((i % 2) + 1) as never, opponentRotation: (((i + 1) % 2) + 1) as never, serving: i % 3 ? "us" : "them", seed: 300 + i }).state;
    const o = beachOutcomes[i % beachOutcomes.length]!;
    out.push({ id: `beach-${i}`, state, choices: { serveTechnique: (["serve-float", "serve-sky-ball", "serve-topspin"] as const)[i % 3], receptionQuality: quality[i % 3], setChoice: sets[i % sets.length], attackOutcome: o, winner: outcomeWinner(o, state.serving, i % 4 < 2 ? "home" : "away") }, seed: i });
  }
  for (const [id, netHeight, startRotation, opponentRotation, attackOutcome, serveTechnique, receptionQuality, setChoice] of [
    ["indoor-shuffle-passing", "women", 6, 3, "error", "serve-jump-topspin", "good", "outside"],
    ["indoor-shuffle-walk", "men", 3, 5, "blocked", "serve-jump-float", "perfect", "pipe"],
    ["indoor-setter-spike", "men", 2, 4, "error", "serve-jump-topspin", "perfect", "quick"],
  ] as const) {
    const state = apply(INITIAL_STATE, { type: "StartMatch", discipline: "indoor", netHeight, system: "5-1", ourRole: "S", startRotation, opponentRotation, serving: "them", seed: 104 + startRotation }).state;
    out.push({ id, state, choices: { attackOutcome, winner: "them", serveTechnique, receptionQuality, setChoice }, seed: 81 + startRotation });
  }
  const blockRecovery = apply(INITIAL_STATE, { type: "StartMatch", discipline: "indoor", netHeight: "men", system: "5-1", ourRole: "S", startRotation: 6, opponentRotation: 1, serving: "them", seed: 110 }).state;
  out.push({ id: "indoor-setter-block-recovery", state: blockRecovery, choices: { attackOutcome: "kill", winner: "us", serveTechnique: "serve-jump-topspin", receptionQuality: "perfect", setChoice: "quick" }, seed: 87 });
  const atNet = apply(INITIAL_STATE, { type: "StartMatch", discipline: "indoor", netHeight: "men", system: "5-1", ourRole: "S", startRotation: 3, serving: "them", seed: 107 }).state;
  out.push({ id: "indoor-net-recovery", state: atNet, choices: { attackOutcome: "kill", winner: "us", serveTechnique: "serve-jump-float", receptionQuality: "perfect", setChoice: "pipe" }, seed: 84 });
  const closing = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "indoor", system: "5-1", ourRole: "S", startRotation: 1, serving: "us", seed: 5 }).state;
  let s = closing;
  for (let i = 0; i < 24; i++) s = advance(s, pointBodies(s, "home", i + 1));
  out.push({ id: "indoor-set-point", state: s, choices: { attackOutcome: "ace", winner: "us" }, seed: 1 });
  let sw = apply(INITIAL_STATE, { type: "StartMatch", netHeight: "men", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: 1, serving: "us", seed: 6 }).state;
  for (let i = 0; i < 6; i++) sw = advance(sw, pointBodies(sw, i % 2 ? "away" : "home", i + 1));
  out.push({ id: "beach-switch", state: sw, choices: { attackOutcome: "kill", winner: sw.serving === "home" ? "them" : "us" }, seed: 2 });
  return out;
};

const rallyOf = (c: Case) => {
  const r = apply(c.state, { type: "PlayRally", choices: c.choices });
  const plan = (r.events[0] as Extract<MatchEvent, { type: "RallyStarted" }>).payload.plan;
  const out = choreographDetailed(c.state, plan, c.seed);
  return { ...out, plan, events: r.events };
};
const CASES = cases();
const RALLIES = CASES.map((c) => ({ c, ...rallyOf(c) }));

const FPS = 30;
const ACCEL_LIMIT = 35;
const onCourt = (t: Timeline, id: string, half: number): boolean => t.players.find((p) => p.id === id)!.keys.some((k) => Math.abs(k.position.z) <= half + 0.5);

const stats = (keys: readonly { timeS: number; position: { x: number; z: number } }[]): { maxSpeed: number; maxAccel: number } => {
  const vel: { t: number; dt: number; x: number; z: number; s: number }[] = [];
  for (let i = 0; i + 1 < keys.length; i++) {
    const dt = keys[i + 1]!.timeS - keys[i]!.timeS;
    if (dt <= 1e-6) continue;
    const x = (keys[i + 1]!.position.x - keys[i]!.position.x) / dt, z = (keys[i + 1]!.position.z - keys[i]!.position.z) / dt;
    vel.push({ t: keys[i + 1]!.timeS, dt, x, z, s: Math.hypot(x, z) });
  }
  let maxAccel = 0;
  for (let i = 0; i + 1 < vel.length; i++) {
    const span = (vel[i + 1]!.dt + vel[i]!.dt) / 2;
    if (span > 1e-3) maxAccel = Math.max(maxAccel, Math.hypot(vel[i + 1]!.x - vel[i]!.x, vel[i + 1]!.z - vel[i]!.z) / span);
  }
  return { maxSpeed: Math.max(0, ...vel.map((v) => v.s)), maxAccel };
};

const minimumPlayerDistance = (paths: readonly (readonly { x: number; z: number }[])[]): number => {
  let closest = Infinity;
  for (const [i, a] of paths.entries()) for (const b of paths.slice(i + 1)) {
    for (let j = 1; j < a.length; j++) {
      const x = a[j - 1]!.x - b[j - 1]!.x, z = a[j - 1]!.z - b[j - 1]!.z;
      const dx = a[j]!.x - b[j]!.x - x, dz = a[j]!.z - b[j]!.z - z;
      const u = Math.max(0, Math.min(1, -(x * dx + z * dz) / (dx * dx + dz * dz || 1)));
      closest = Math.min(closest, Math.hypot(x + dx * u, z + dz * u));
    }
  }
  return closest;
};

const lineup = (t: Timeline, team: Team, at: number): Record<string, { x: number; z: number }> => {
  const snap = sampleTimeline(t, at);
  return Object.fromEntries(snap.players.filter((p) => p.team === team).map((p) => [p.role.toUpperCase(), team === "home" ? { x: p.position.x, z: p.position.z } : { x: -p.position.x, z: -p.position.z }]));
};

describe("choreography invariants", () => {
  it("covers every outcome, set choice, serve, quality, rotation and both disciplines", () => {
    expect(new Set(CASES.map((c) => c.choices.attackOutcome)).size).toBe(6);
    expect(new Set(CASES.map((c) => c.choices.setChoice).filter(Boolean)).size).toBe(5);
    expect(RALLIES.length).toBeGreaterThanOrEqual(40);
  });
  it("is a valid Timeline whose players all have keys at every frame", () => {
    for (const { c, timeline } of RALLIES) {
      expect(timelineIssues(timeline), c.id).toEqual([]);
      const half = timeline.discipline === "indoor" ? 4.5 : 4;
      const on = timeline.players.filter((p) => onCourt(timeline, p.id, half) && Math.abs(p.keys[0]!.position.z) <= half + 0.5);
      expect(timeline.players.length, c.id).toBe(timeline.discipline === "indoor" ? 14 : 4);
      expect(on.length, c.id).toBeGreaterThanOrEqual(timeline.discipline === "indoor" ? 12 : 4);
      for (const p of timeline.players) {
        expect(p.keys[0]!.timeS).toBe(0);
        expect(p.keys[p.keys.length - 1]!.timeS).toBeCloseTo(timeline.durationS, 6);
        for (let i = 1; i < p.keys.length; i++) expect(p.keys[i]!.timeS - p.keys[i - 1]!.timeS, `${c.id} ${p.id}`).toBeLessThanOrEqual(1 / FPS + 1e-6);
      }
      expect(timeline.ball.keys[0]!.timeS).toBe(0);
    }
  });
  it("puts the ball on a player's contact anchor within 15 cm and one frame at every contact", () => {
    for (const { c, timeline, plan } of RALLIES) {
      for (const s of plan.steps) {
        const id = `${s.team}-${s.role.toLowerCase()}`;
        const dists = [-1, 0, 1].map((f) => {
          const t = Math.max(0, s.t + f / FPS);
          const p = sampleTimeline(timeline, t).players.find((q) => q.id === id)!;
          const a = contactFromPosition(p.position, p.facingRad + 0, playedBy(s.technique, timeline.discipline).contract, p.clipTimeS, p.mirror);
          const b = ballPositionAt(timeline.ball.keys, s.t);
          return Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
        });
        expect(Math.min(...dists), `${c.id} ${s.kind} ${id}`).toBeLessThanOrEqual(0.15);
        const exact = ballPositionAt(timeline.ball.keys, s.t);
        expect(Math.hypot(exact.x - s.at.x, exact.y - s.at.y, exact.z - s.at.z), `${c.id} ${s.kind}`).toBeLessThan(0.01);
        const clip = sampleTimeline(timeline, s.t).players.find((q) => q.id === id)!;
        expect(clip.clipTimeS, `${c.id} ${s.kind} clip time`).toBeGreaterThan(0.2);
      }
    }
  });
  it("keeps the cut-shot approach smooth across the setter's contact", () => {
    const state = apply(INITIAL_STATE, { type: "StartMatch", discipline: "beach", netHeight: "women", system: "beach-2", ourRole: "P1", startRotation: 1, opponentRotation: 1, serving: "us", seed: 105 }).state;
    const { timeline, plan } = rallyOf({ id: "cut-shot-approach", state, choices: { attackOutcome: "kill", winner: "them", serveTechnique: "serve-sky-ball", receptionQuality: "good", setChoice: "quick" }, seed: 82 });
    const setTime = plan.steps.find(step => step.kind === "set")!.t;
    const approach = timeline.players.find(player => player.id === "away-p2")!.keys.filter(key => Math.abs(key.timeS - setTime) <= 0.1);
    expect(approach.length).toBeGreaterThan(5);
    expect(approach.every(key => key.clip === "cut-shot")).toBe(true);
    expect(stats(approach).maxAccel).toBeLessThanOrEqual(14);
  });
  it("lets no player exceed 6 m/s or the acceleration limit, and nobody arrives late", () => {
    for (const { c, timeline, diagnostics } of RALLIES) {
      for (const p of timeline.players) {
        const s = stats(p.keys);
        expect(s.maxSpeed, `${c.id} ${p.id} speed`).toBeLessThanOrEqual(6);
        expect(s.maxAccel, `${c.id} ${p.id} accel`).toBeLessThanOrEqual(ACCEL_LIMIT);
        expect(diagnostics.lateness[p.id], `${c.id} ${p.id} late`).toBeLessThanOrEqual(0.05);
      }
    }
  });
  it("plays every clip from the court point of its act: the figure stands still under a clip without travel and follows the pelvis path of the clip exactly under a clip with travel", () => {
    let travelling = 0, standing = 0, mirrored = 0;
    for (const { c, timeline } of RALLIES) {
      for (const p of timeline.players) {
        const clips = new Map<string, typeof p.keys>();
        for (const k of p.keys) {
          if (contractOf(timeline.discipline, k.clip).loop || k.clip === "celebrate") continue;
          const key = `${k.clip}${k.mirror ? "~" : ""}@${(k.timeS - k.clipTimeS).toFixed(3)}`;
          clips.set(key, [...(clips.get(key) ?? []), k]);
        }
        for (const [name, keys] of clips) {
          const clip = name.split("@")[0]!.replace("~", "");
          const contract = DERIVED.players[timeline.discipline].clips[clip]!;
          const last = keys[keys.length - 1]!, mirror = last.mirror === true;
          if (mirror) mirrored++;
          const mid = keys.find((k) => k.clipTimeS >= (contract.contactS ?? 0) - 1e-9);
          if (!mid) continue;
          const back = positionAt({ x: 0, y: 0, z: 0 }, last.facingRad, contract, mid.clipTimeS, mirror);
          const court = { x: mid.position.x - back.x, y: 0, z: mid.position.z - back.z };
          for (const k of keys.filter((q) => q.clipTimeS >= 0.45)) {
            const want = positionAt(court, last.facingRad, contract, k.clipTimeS, mirror);
            expect(Math.hypot(k.position.x - want.x, k.position.z - want.z), `${c.id} ${p.id} ${name} t=${k.timeS.toFixed(2)}`).toBeLessThan(0.002);
          }
          if (contract.travel) travelling++; else standing++;
        }
      }
    }
    expect(travelling).toBeGreaterThan(20);
    expect(standing).toBeGreaterThan(10);
    expect(mirrored).toBeGreaterThan(0);
  });
  it("hits at the real contact heights of the players: the indoor spike ball centre at 3.1 m, the beach spike lower, the planned contact height equals the clip's", () => {
    let indoor = 0, beach = 0;
    for (const { c, plan } of RALLIES) {
      for (const s of plan.steps) {
        expect(s.at.y, `${c.id} ${s.technique}`).toBeCloseTo(reachOf(s.technique, plan.discipline), 3);
        if (s.kind === "attack") {
          if (plan.discipline === "indoor") { if (s.technique.startsWith("attack-spike")) expect(s.at.y).toBeGreaterThan(3.05); indoor++; } else { expect(s.at.y).toBeLessThan(2.8); beach++; }
        }
      }
    }
    expect(indoor).toBeGreaterThan(10);
    expect(beach).toBeGreaterThan(3);
    const spike = playedBy("attack-spike-line", "indoor").contract.contact!.heightM;
    expect(spike).toBeGreaterThan(3.05);
    expect(spike).toBeLessThan(3.15);
  });
  it("plays the beach back set with the back set clip of the beach player and mirrors a dig for the side the plan asks", () => {
    const timelines = RALLIES.filter((r) => r.c.state.discipline === "beach" && r.plan.steps.some((x) => x.technique === "set-hand-back"));
    expect(timelines.length).toBeGreaterThan(0);
    for (const { timeline, plan } of timelines) {
      const s = plan.steps.find((x) => x.kind === "set")!;
      expect(s.technique).toBe("set-hand-back");
      const p = sampleTimeline(timeline, s.t).players.find((q) => q.id === `${s.team}-${s.role.toLowerCase()}`)!;
      expect(p.clip).toBe("back-set");
    }
    const digs = RALLIES.flatMap((r) => r.plan.steps.filter((x) => x.kind === "dig").map((x) => ({ r, x })));
    expect(digs.length).toBeGreaterThan(0);
    for (const { r, x } of digs) {
      const p = sampleTimeline(r.timeline, x.t).players.find((q) => q.id === `${x.team}-${x.role.toLowerCase()}`)!;
      expect(p.clip).toBe("dig");
      expect(p.mirror, `${r.c.id}`).toBe(x.mirror === true);
    }
  });
  it("gives teammates clearance through crossing runs and rotations", () => {
    for (const { c, timeline } of RALLIES) {
      expect(minimumPlayerDistance(timeline.players.map(p => p.keys.map(k => k.position))), c.id).toBeGreaterThan(0.52);
      if (c.id === "indoor-setter-block-recovery") {
        const paths = ["home-s", "away-mb1"].map(id => timeline.players.find(p => p.id === id)!.keys.filter(k => k.timeS >= 6.73 && k.timeS <= 6.82).map(k => k.position));
        expect(minimumPlayerDistance(paths)).toBeGreaterThan(1.18);
      }
      if (c.id === "indoor-net-recovery") {
        const dead = (timeline.events ?? []).find(event => event.key === "rally.landed-in")!.timeS;
        const paths = ["home-s", "away-mb1"].map(id => timeline.players.find(p => p.id === id)!.keys.filter(k => k.timeS >= dead).map(k => k.position));
        expect(minimumPlayerDistance(paths)).toBeGreaterThan(1.32);
      }
      if (c.id === "beach-switch") {
        const departure = (timeline.events ?? []).find(event => event.key === "rally.sides-switched")!.timeS;
        const paths = timeline.players.map(p => p.keys.filter(k => k.timeS >= departure).map(k => k.position));
        expect(minimumPlayerDistance(paths)).toBeGreaterThan(0.9);
        for (const path of paths) {
          for (const z of [-5.5, 5.5]) {
            const post = path.map(() => ({ x: 0, z }));
            expect(minimumPlayerDistance([path, post]), `switch post at ${z} m`).toBeGreaterThan(1.0);
          }
          for (let i = 1; i < path.length; i++) {
            const a = path[i - 1]!, b = path[i]!;
            if (a.x * b.x > 0) continue;
            const crossingZ = a.z + (b.z - a.z) * a.x / (a.x - b.x);
            expect(Math.abs(crossingZ)).toBeGreaterThan(6.5);
          }
        }
      }
    }
  });
  it.each(["men", "women"] as const)("leaves room across the net when a beach blocker turns after landing on the %s net", netHeight => {
    for (const serving of ["us", "them"] as const) {
      let state = apply(INITIAL_STATE, { type: "StartMatch", discipline: "beach", system: "beach-2", ourRole: "P1", startRotation: 1, serving, netHeight, seed: 105 }).state;
      for (let i = 0; i < 6; i++) state = advance(state, pointBodies(state, i % 2 ? "away" : "home", i + 1));
      const { timeline } = rallyOf({ id: "block-recovery", state, seed: 82, choices: { attackOutcome: "dug", winner: state.serving === "home" ? "us" : "them", serveTechnique: "serve-sky-ball", receptionQuality: "good", setChoice: "back-row" } });
      const pair = timeline.players.filter(p => p.id.endsWith("-p1"));
      const landing = Math.min(...pair.flatMap(p => p.keys.filter((k,i) => k.clip === "ready-stance" && p.keys[i-1]?.clip === "block-jump").map(k => k.timeS)));
      expect(landing).toBeLessThan(timeline.durationS);
      const paths = pair.map(p => p.keys.filter(k => k.timeS >= landing && k.timeS < landing + 0.2).map(k => k.position));
      expect(minimumPlayerDistance(paths)).toBeGreaterThan(1.44);
    }
  });
  it.each([
    ["indoor-shuffle-passing", "home-opp", "home-mb1", 5.2, 5.69, 1.34],
    ["indoor-shuffle-walk", "home-opp", "home-oh2", 4.1, 4.17, 1.34],
    ["indoor-setter-spike", "home-s", "home-mb1", 6.50, 6.57, 1.46],
  ] as const)("keeps the measured body workspace during %s", (id, first, second, from, until, minimum) => {
    const { timeline } = RALLIES.find(r => r.c.id === id)!;
    const paths = [first, second].map(player => timeline.players.find(p => p.id === player)!.keys.filter(k => k.timeS >= from && k.timeS <= until).map(k => k.position));
    expect(paths[0]!.length).toBeGreaterThan(1);
    expect(minimumPlayerDistance(paths)).toBeGreaterThan(minimum);
  });
  it("keeps every on-court player in its own half until the rally ends", () => {
    for (const { c, timeline, diagnostics } of RALLIES) {
      const half = timeline.discipline === "indoor" ? 4.5 : 4;
      for (const p of timeline.players) {
        for (const k of p.keys) {
          if (k.timeS > diagnostics.rallyEndS || Math.abs(k.position.z) > half + 0.5) continue;
          expect(p.team === "home" ? k.position.x : -k.position.x, `${c.id} ${p.id} t=${k.timeS.toFixed(2)}`).toBeLessThanOrEqual(0.001);
        }
      }
    }
  });
  it("starts with legal formations: the receiving team in rotational order, the serving team inside its half with the server behind the line", () => {
    for (const { c, timeline } of RALLIES) {
      const sys = systemById(c.state.system);
      const half = c.state.discipline === "indoor" ? INDOOR_HALF : BEACH_HALF;
      for (const team of ["home", "away"] as const) {
        const pos = Object.fromEntries(Object.entries(lineup(timeline, team, 0)).filter(([r]) => rolesOnCourt(c.state, team).includes(r as RoleId)));
        const v = team === c.state.serving ? serveViolations(sys, pos as never, c.state.rotation[team] as never) : c.state.discipline === "indoor" ? overlapViolations(pos as never, c.state.rotation[team] as never) : courtViolations(pos as never, half);
        expect(v, `${c.id} ${team}`).toEqual([]);
        expect(pos, `${c.id} ${team}`).toEqual(expect.objectContaining(Object.fromEntries(Object.entries(slots(c.state, team, team === c.state.serving ? "serve" : "receive")).map(([r, p]) => [r, expect.objectContaining({ x: expect.closeTo(p!.x, 3), z: expect.closeTo(p!.z, 3) })]))));
      }
    }
  });
  it("ends on the legal start formation of the next rally with the rotation applied", () => {
    for (const { c, timeline, plan } of RALLIES) {
      if (c.id === "indoor-set-point") continue;
      const next = advance(c.state, pointBodies(c.state, plan.winner, 1));
      const sys = systemById(next.system);
      const switched = pointBodies(c.state, plan.winner, 1).some((b) => b.type === "SidesSwitched");
      for (const team of ["home", "away"] as const) {
        let pos = lineup(timeline, team, timeline.durationS);
        if (switched) pos = Object.fromEntries(Object.entries(pos).map(([r, p]) => [r, { x: -p.x, z: -p.z }]));
        const on = Object.fromEntries(Object.entries(pos).filter(([r]) => rolesOnCourt(next, team).includes(r as RoleId)));
        const expected = slots(next, team, team === next.serving ? "serve" : "receive");
        for (const [r, p] of Object.entries(expected)) expect(Math.hypot(on[r]!.x - p!.x, on[r]!.z - p!.z), `${c.id} ${team} ${r}`).toBeLessThan(0.02);
        const v = team === next.serving ? serveViolations(sys, on as never, next.rotation[team] as never) : next.discipline === "indoor" ? overlapViolations(on as never, next.rotation[team] as never) : [];
        expect(v, `${c.id} ${team}`).toEqual([]);
      }
    }
  });
  it("clears the net by at least 15 cm at every crossing and reports each crossing as an event", () => {
    for (const { c, timeline, plan, events } of RALLIES) {
      const crossed = events.filter((e) => e.type === "BallCrossedNet");
      expect(crossed.length, c.id).toBe(plan.crossings.length);
      for (const x of plan.crossings) expect(x.clearanceM, c.id).toBeGreaterThanOrEqual(0.15);
      const keys = timeline.ball.keys;
      const radiusM = timeline.ball.radiusM;
      if (radiusM === undefined) throw new Error(`Missing ball radius in ${c.id}`);
      let n = 0;
      for (let i = 0; i + 1 < keys.length; i++) {
        const a = keys[i]!, b = keys[i + 1]!;
        if (a.timeS < b.timeS && a.position.x * b.position.x < 0 && a.visible !== false) {
          n++;
          expect(Math.min(a.position.y, b.position.y), `${c.id} ball over the net`).toBeGreaterThan(c.state.netHeightM + radiusM);
        }
      }
      expect(n, c.id).toBeGreaterThanOrEqual(plan.crossings.length);
    }
  });
  it("lands where the plan says and agrees with BallLanded and the winner", () => {
    for (const { c, timeline, plan, events } of RALLIES) {
      const landed = events.find((e) => e.type === "BallLanded")!.payload as { t: number; position: { x: number; y: number; z: number }; inBounds: boolean };
      const b = ballPositionAt(timeline.ball.keys, landed.t);
      expect(Math.hypot(b.x - landed.position.x, b.z - landed.position.z), c.id).toBeLessThan(0.02);
      expect(b.y, c.id).toBeLessThan(0.2);
      expect(plan.winner, c.id).toBe(c.choices.winner === "us" ? "home" : "away");
      if (c.choices.attackOutcome === "error" || c.choices.attackOutcome === "serve-error") expect(landed.inBounds, c.id).toBe(false);
      if (c.choices.attackOutcome === "kill" || c.choices.attackOutcome === "ace") expect(landed.inBounds, c.id).toBe(true);
    }
  });
  it("is deterministic per seed and varies with the seed only in stance phases", () => {
    const { c, plan } = RALLIES[2]!;
    const a = JSON.stringify(choreograph(c.state, plan, 5));
    expect(JSON.stringify(choreograph(c.state, plan, 5))).toBe(a);
    const other = choreograph(c.state, plan, 6);
    expect(JSON.stringify(other)).not.toBe(a);
    const base = choreograph(c.state, plan, 5);
    expect(other.ball).toEqual(base.ball);
    expect(other.players.map((p) => p.keys.map((k) => [k.timeS, k.position, k.facingRad]))).toEqual(base.players.map((p) => p.keys.map((k) => [k.timeS, k.position, k.facingRad])));
    expect(JSON.stringify(planRally(c.state, c.choices).plan)).toBe(JSON.stringify(plan));
  });
  it("stops on cancellation and reports progress", () => {
    const { c, plan } = RALLIES[0]!;
    const ac = new AbortController();
    ac.abort(new Error("stop"));
    expect(() => choreograph(c.state, plan, 1, { signal: ac.signal })).toThrow("stop");
    const marks: number[] = [];
    choreograph(c.state, plan, 1, { progress: (f) => marks.push(f) });
    expect(marks[0]).toBe(0);
    expect(marks[marks.length - 1]).toBe(1);
    expect(marks).toEqual([...marks].sort((x, y) => x - y));
  });
  it("shows the serve in the server's hand, a toss, and the hit at the clip contact time", () => {
    for (const { c, timeline, plan } of RALLIES.filter((r) => r.c.choices.attackOutcome === "ace")) {
      const s0 = plan.steps[0]!;
      const head = ballPositionAt(timeline.ball.keys, 0);
      const server = timeline.players.find((p) => p.id === `${s0.team}-${s0.role.toLowerCase()}`)!;
      expect(Math.hypot(head.x - server.keys[0]!.position.x, head.z - server.keys[0]!.position.z), c.id).toBeLessThan(0.7);
      const toss = ballPositionAt(timeline.ball.keys, s0.t - 0.2);
      expect(toss.y, c.id).toBeGreaterThan(0.9);
    }
  });
});

const DUMP = ["indoor-1", "indoor-2", "indoor-4", "beach-2", "beach-switch", "indoor-shuffle-passing"];
const round = (v: number, d: number) => Math.round(v * 10 ** d) / 10 ** d + 0;

describe("choreography numbers equal numpy and shapely", () => {
  const dump = {
    rallies: RALLIES.filter((r) => DUMP.includes(r.c.id)).map((r) => ({
      id: r.c.id,
      landingS: r.plan.landing.t,
      halfWidth: r.timeline.discipline === "indoor" ? 4.5 : 4,
      netHeight: r.c.state.netHeightM,
      ballRadius: r.timeline.ball.radiusM,
      players: r.timeline.players.map((p) => ({ id: p.id, team: p.team, keys: p.keys.map((k) => [round(k.timeS, 5), round(k.position.x, 4), round(k.position.z, 4)]) })),
      ball: r.timeline.ball.keys.filter((k) => k.visible !== false).map((k) => [round(k.timeS, 5), round(k.position.x, 5), round(k.position.y, 5), round(k.position.z, 5)]),
    })),
  };
  if (process.env.VOLLEYBALL_WRITE_FIXTURES) {
    mkdirSync(resolve(root, "🧫️fixtures", "🎬️rally-choreo"), { recursive: true });
    writeFileSync(resolve(root, "🧫️fixtures", "🎬️rally-choreo", "🔣️.json"), JSON.stringify(dump) + "\n");
  }
  it("matches the committed dump, so the oracle checks the current choreography", () => {
    const committed = read("🧫️fixtures", "🎬️rally-choreo", "🔣️.json");
    expect(committed).toEqual(dump);
  });
  it("agrees with the oracle on speed, acceleration, own half and net clearance", () => {
    expect(fixture.choreo?.length).toBe(DUMP.length);
    for (const o of fixture.choreo ?? []) {
      const r = RALLIES.find((x) => x.c.id === o.id)!;
      const paths = r.timeline.players.map(p => p.keys.map(k => ({ x: round(k.position.x, 4), z: round(k.position.z, 4) })));
      expect(minimumPlayerDistance(paths), o.id).toBeCloseTo(o.minimumPlayerDistance, 7);
      if (o.id === "indoor-shuffle-passing") {
        const pair = ["home-opp", "home-mb1"].map(id => r.timeline.players.find(p => p.id === id)!.keys.filter(k => round(k.timeS, 5) >= 5.2 && round(k.timeS, 5) <= 5.69).map(k => ({ x: round(k.position.x, 4), z: round(k.position.z, 4) })));
        expect(o.shuffleDistance).toBeGreaterThan(1.34);
        expect(minimumPlayerDistance(pair)).toBeCloseTo(o.shuffleDistance!, 7);
      }
      for (const p of r.timeline.players) {
        const mine = stats(p.keys.map((k) => ({ timeS: round(k.timeS, 5), position: { x: round(k.position.x, 4), z: round(k.position.z, 4) } })));
        expect(o.players[p.id]!.maxSpeed, `${o.id} ${p.id}`).toBeCloseTo(mine.maxSpeed, 6);
        expect(o.players[p.id]!.maxAccel, `${o.id} ${p.id}`).toBeCloseTo(mine.maxAccel, 4);
        expect(o.players[p.id]!.ownHalf, `${o.id} ${p.id}`).toBe(true);
      }
      expect(o.clearances.length, o.id).toBeGreaterThanOrEqual(r.plan.crossings.length);
      for (const x of r.plan.crossings) expect(Math.min(...o.clearances.map((c) => Math.abs(c - x.clearanceM))), o.id).toBeLessThan(0.01);
    }
  });
});
