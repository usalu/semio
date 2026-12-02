/** 🎬️ The match of a session is the rally module's match: the setup starts it, every decision is a `PlayRally`, and the score, the rotation and the server after each rally equal the independent numpy oracle on 16 seeded matches of 20 rallies; the legality of a decision follows the rules the library enforces; undo is a replay that reuses every rally it already holds; a replay can be cancelled.
 * @see ./🐍️.py — the numpy oracle that writes `🧫️fixtures/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification
 * @see ../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️match/🟦️.ts */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { apply, INITIAL_STATE } from "../../../🔨️modules/🎬️rally/🟦️.ts";
import { legalWinners, logOf, previewOfSetup, replayMatch, rotationFor, startLog, startOf, viewOf, zoneRoles } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️match/🟦️.ts";
import { choicesOf } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️rally/🟦️.ts";
import { OUTCOMES, type RallyChoices, type Rotation, type Setup, type Side } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🟦️.ts";

type Case = { readonly id: string; readonly setup: { readonly discipline: "indoor" | "beach"; readonly rotation: Rotation; readonly serving: boolean }; readonly winners: readonly Side[]; readonly after: readonly { readonly us: number; readonly them: number; readonly rotation: number; readonly serving: boolean }[] };
const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "🧫️fixtures/🔣️.json"), "utf8")) as { readonly cases: readonly Case[]; readonly sideOutFromS1ToS6: readonly number[] };
const setupOf = (kase: Case["setup"], bestOf: Setup["bestOf"] = 5): Setup => ({ ...kase, net: "men", role: kase.discipline === "beach" ? "P1" : "S", bestOf });

async function play(setup: Setup, winners: readonly Side[]): Promise<readonly RallyChoices[]> {
  const commands: RallyChoices[] = [];
  let log = startLog(setup);
  for (const winner of winners) {
    const view = viewOf(log);
    commands.push(choicesOf({}, winner, view.serving));
    log = await replayMatch(setup, commands, {}, log);
  }
  return commands;
}

describe("against the oracle", () => {
  it.each(fixture.cases.map((kase) => [kase.id, kase] as const))("replays %s after every rally", async (_id, kase) => {
    const setup = setupOf(kase.setup);
    const commands = await play(setup, kase.winners);
    const log = await replayMatch(setup, commands);
    expect(log.states.length).toBe(kase.winners.length + 1);
    kase.after.forEach((expected, index) => {
      const view = viewOf({ ...log, states: log.states.slice(0, index + 2), commands: log.commands.slice(0, index + 1), events: log.events.slice(0, index + 2) });
      expect({ us: view.points.us, them: view.points.them, rotation: view.rotation, serving: view.serving }).toEqual(expected);
    });
  }, 30_000);
});

describe("the rules", () => {
  const indoor = (rotation: Rotation, serving: boolean): Setup => ({ discipline: "indoor", net: "men", role: "S", rotation, serving, bestOf: 5 });
  it("rotates S1 to S6, S6 to S5 and so on on a side-out", async () => {
    const rotations: number[] = [];
    for (const rotation of [1, 2, 3, 4, 5, 6] as const) rotations.push(viewOf(await replayMatch(indoor(rotation, false), [choicesOf({}, "us", false)])).rotation);
    expect(rotations).toEqual(fixture.sideOutFromS1ToS6);
  });
  it("starts every setup of the catalog in a legal formation with the reader's role explained in both languages", () => {
    for (const discipline of ["indoor", "beach"] as const)
      for (const serving of [false, true])
        for (let rotation = 1; rotation <= (discipline === "indoor" ? 6 : 2); rotation++) {
          const roles = discipline === "indoor" ? (["S", "OPP", "OH1", "OH2", "MB1", "MB2", "L"] as const) : (["P1", "P2"] as const);
          for (const role of roles) {
            const view = previewOfSetup({ discipline, net: "men", role, rotation: rotation as Rotation, serving, bestOf: 1 });
            expect(view.violations, `${discipline} ${rotation} ${serving} ${role}`).toEqual([]);
            expect(view.view.explanation.en.length).toBeGreaterThan(20);
            expect(view.view.explanation.de.length).toBeGreaterThan(20);
          }
        }
  });
  it("lets only the rules' side win each outcome, checked against the library's own refusal", () => {
    const sides: readonly Side[] = ["us", "them"];
    for (const serving of [false, true]) {
      const state = apply(INITIAL_STATE, startOf({ discipline: "indoor", net: "men", role: "S", rotation: 2, serving, bestOf: 5 })).state;
      for (const outcome of OUTCOMES) for (const winner of sides) {
        const legal = legalWinners(state.serving === "home", outcome).includes(winner);
        let accepted = true;
        try {
          apply(state, { type: "PlayRally", choices: { winner, attackOutcome: outcome } });
        } catch (error) {
          accepted = !(error instanceof RangeError);
        }
        expect(accepted, `${serving ? "we serve" : "we receive"}: ${outcome} won by ${winner}`).toBe(legal);
      }
    }
  });
  it("picks the outcome the winner implies", () => {
    expect(choicesOf({}, "us", false)).toEqual({ winner: "us", attackOutcome: "kill" });
    expect(choicesOf({}, "them", false)).toEqual({ winner: "them", attackOutcome: "blocked" });
    expect(choicesOf({ outcome: "ace", serve: "serve-topspin" }, "us", true)).toEqual({ winner: "us", attackOutcome: "ace", serveTechnique: "serve-topspin" });
  });
  it("replays on top of what it already holds and cuts back to a shorter list (undo)", async () => {
    const setup = indoor(1, false);
    const decisions = await play(setup, ["us", "them", "them", "us", "us"]);
    const full = await replayMatch(setup, decisions);
    const undone = await replayMatch(setup, decisions.slice(0, -1), {}, full);
    expect(undone.states).toEqual(full.states.slice(0, -1));
    expect(undone.events.length).toBe(full.events.length - 1);
    expect(undone.states[2]).toBe(full.states[2]);
    const again = await replayMatch(setup, decisions, {}, undone);
    expect(again.states.slice(0, 5)).toEqual(full.states.slice(0, 5));
    expect(viewOf(again)).toEqual(viewOf(full));
  }, 30_000);
  it("reports progress and stops when cancelled", async () => {
    const setup = indoor(1, false);
    const decisions = await play(setup, ["us", "them", "us", "them"]);
    const seen: number[] = [];
    await replayMatch(setup, decisions, { onProgress: (fraction) => seen.push(fraction) });
    expect(seen[0]).toBe(0);
    expect(seen.at(-1)).toBe(1);
    const abort = new AbortController();
    const pending = replayMatch(setup, decisions, { signal: abort.signal, onProgress: (fraction) => fraction >= 0.5 && abort.abort() });
    await expect(pending).rejects.toBeDefined();
  }, 30_000);
  it("writes the facts of a rally in the log, language free", async () => {
    const setup = indoor(1, false);
    const log = await replayMatch(setup, [choicesOf({}, "us", false)]);
    const view = viewOf(log);
    const kinds = logOf(view.events, view.system).map((line) => line.kind);
    expect(kinds).toEqual(expect.arrayContaining(["rally", "landed", "point", "side-out", "rotated"]));
    expect(kinds[0]).toBe("rally");
  });
  it("finishes the match when the last set is won and refuses further decisions", async () => {
    const setup: Setup = { discipline: "indoor", net: "men", role: "S", rotation: 1, serving: false, bestOf: 1 };
    let log = startLog(setup);
    const commands: RallyChoices[] = [];
    for (let rally = 0; rally < 25; rally++) {
      commands.push(choicesOf({}, "us", viewOf(log).serving));
      log = await replayMatch(setup, commands, {}, log);
    }
    const view = viewOf(log);
    expect(view.winner).toBe("us");
    expect(view.points.us).toBe(25);
    await expect(replayMatch(setup, [...commands, choicesOf({}, "us", true)], {}, log)).rejects.toBeInstanceOf(RangeError);
  }, 60_000);
  it("finds, for every role, the rotation that puts it in a zone", () => {
    const setup: Setup = { discipline: "indoor", net: "men", role: "OH1", rotation: 1, serving: false, bestOf: 1 };
    for (const role of ["S", "OPP", "OH1", "OH2", "MB1", "MB2"] as const) for (let rotation = 1; rotation <= 6; rotation++) {
      const zone = Number(Object.entries(zoneRoles(setup, rotation as Rotation)).find(([, who]) => who === role)?.[0]);
      if (Number.isFinite(zone)) expect(zoneRoles(setup, rotationFor(setup, role, zone)!)[zone]).toBe(role);
    }
  });
});

it("continues each decision from the preview into the decisive action and rotation", async () => {
  const { previewRally, resultRally } = await import("../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️rally/🟦️.ts");
  const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
  for (const discipline of ["indoor", "beach"] as const) for (const serving of [false, true]) for (const outcome of [undefined, "dug", "kill", "blocked", "ace", "serve-error", "error"] as const) {
    const setup: Setup = { discipline, net: "men", role: discipline === "indoor" ? "S" : "P1", rotation: 1, serving, bestOf: 1 };
    const before = viewOf(startLog(setup));
    const draft = outcome === undefined ? {} : { outcome };
    const preview = await previewRally(before, draft);
    for (const winner of legalWinners(serving, outcome)) {
      const log = await replayMatch(setup, [choicesOf(draft, winner, serving)]);
      const started = log.events[1]!.find((event) => event.type === "RallyStarted")!;
      if (started.type !== "RallyStarted") throw new Error("missing rally");
      const result = await resultRally(before, started.payload.plan);
      const time = preview.timeline.durationS;
      const distance = (x: { x: number; y: number; z: number }, y: { x: number; y: number; z: number }) => Math.hypot(x.x-y.x, x.y-y.y, x.z-y.z);
      const serve = preview.plan.steps.find((step) => step.kind === "serve")!.t;
      for (const instant of [0, serve / 2, serve - 0.1, serve, time]) {
        const a = sampleTimeline(preview.timeline, instant);
        const b = sampleTimeline(result.timeline, instant);
        expect(distance(a.ball.position, b.ball.position), `${discipline} ${serving} ${outcome} ${winner} ball at ${instant}`).toBe(0);
        for (const [index, player] of a.players.entries()) {
          const other = b.players[index]!;
          const label = `${discipline} ${serving} ${outcome} ${winner} ${player.id} at ${instant}`;
          expect(distance(player.position, other.position), `${label} position`).toBe(0);
          expect(Math.abs(Math.atan2(Math.sin(player.facingRad - other.facingRad), Math.cos(player.facingRad - other.facingRad))), `${label} facing`).toBe(0);
          expect([player.clip, player.mirror], `${label} clip`).toEqual([other.clip, other.mirror]);
          expect(Math.abs(player.clipTimeS - other.clipTimeS), `${label} clip time`).toBe(0);
        }
      }
      const position = (keys: readonly { readonly timeS: number; readonly position: { readonly x: number; readonly y: number; readonly z: number } }[]) => {
        const index = keys.findLastIndex((key) => key.timeS <= time);
        const left = keys[Math.max(0, index)]!, right = keys[Math.min(keys.length - 1, index + 1)]!;
        const fraction = right.timeS > left.timeS ? (time - left.timeS) / (right.timeS - left.timeS) : 0;
        return { x: left.position.x + (right.position.x - left.position.x) * fraction, y: left.position.y + (right.position.y - left.position.y) * fraction, z: left.position.z + (right.position.z - left.position.z) * fraction };
      };
      expect(Math.max(...preview.timeline.players.map((player, index) => distance(position(player.keys), position(result.timeline.players[index]!.keys))))).toBe(0);
      if (outcome === undefined) expect(result.plan.steps.find((step) => step.kind === "attack")!.t).toBeGreaterThan(time);
      if (outcome === "dug") expect(result.plan.steps.filter((step) => step.kind === "attack")[1]!.t).toBeGreaterThan(time);
      expect(result.timeline.durationS).toBeGreaterThan(result.plan.landing.t);
      if ((winner === "us") !== serving) {
        expect(log.events[1]!.some((event) => event.type === "Rotated")).toBe(true);
        expect(result.timeline.events!.find((event) => event.key === "rally.rotated")!.timeS).toBeGreaterThan(result.plan.landing.t);
      }
    }
  }
}, 60_000);
it("compares default branches at reception", async () => {
  const { resultRally } = await import("../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️rally/🟦️.ts");
  const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
  const setup: Setup = { discipline: "indoor", net: "men", role: "S", rotation: 1, serving: false, bestOf: 1 };
  const before = viewOf(startLog(setup));
  const results = await Promise.all((["us", "them"] as const).map(async (winner) => {
    const log = await replayMatch(setup, [choicesOf({}, winner, false)]);
    const started = log.events[1]!.find((event) => event.type === "RallyStarted")!;
    if (started.type !== "RallyStarted") throw new Error("missing rally");
    return resultRally(before, started.payload.plan);
  }));
  const time = results[0]!.plan.steps.find((step) => step.kind === "receive")!.t;
  const a = sampleTimeline(results[0]!.timeline, time), b = sampleTimeline(results[1]!.timeline, time);
  expect(Math.max(...a.players.map((p,i) => Math.hypot(p.position.x-b.players[i]!.position.x,p.position.z-b.players[i]!.position.z)))).toBeGreaterThan(0.1);
});
