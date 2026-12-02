/** 🎞️ The rally on the stage is a valid, deterministic timeline for every setup and every draft: the preview ends at its decision boundary, the result of a decided rally carries the decisive action and point, the side-out and the reader's way to the next start, labels are translation keys the bundles know, the overlap guides belong to the receiving indoor team, and technique demos leave the contact with the catalog's speed on the clip's beat.
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️rally/🟦️.ts */
import { describe, expect, it } from "vitest";
import { timelineIssues } from "../../../🧬️schema/🎬️timeline/🟦️.ts";
import { BUNDLES } from "../../🎯️targets/⚛️react/🔨️modules/🌐️i18n/🟦️.ts";
import { previewOfSetup, replayMatch, viewOf, startLog } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️match/🟦️.ts";
import { choicesOf, previewChoices, previewRally, resultRally, type Draft } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️rally/🟦️.ts";
import { loadTechniques } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/📚️catalogs/🟦️.ts";
import { techniqueTimeline } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎯️technique-demo/🟦️.ts";
import { OUTCOMES, QUALITIES, type Rotation, type Setup } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🟦️.ts";

const setups = (): Setup[] => [
  ...([1, 2, 3, 4, 5, 6] as const).flatMap((rotation) => [false, true].map((serving): Setup => ({ discipline: "indoor", net: "men", role: "OH1", rotation: rotation as Rotation, serving, bestOf: 1 }))),
  ...([1, 2] as const).flatMap((rotation) => [false, true].map((serving): Setup => ({ discipline: "beach", net: "men", role: "P1", rotation: rotation as Rotation, serving, bestOf: 1 }))),
];

describe("the preview", () => {
  it.each(setups().map((setup) => [`${setup.discipline} ${setup.rotation} ${setup.serving ? "serve" : "receive"}`, setup] as const))("is a valid timeline for %s that ends at the serve", async (_name, setup) => {
    const before = previewOfSetup(setup);
    const staged = await previewRally(before, {});
    expect(timelineIssues(staged.timeline)).toEqual([]);
    expect(staged.timeline.durationS).toBe(staged.plan.steps.find((step) => step.kind === "serve")!.t);
    const log = await replayMatch(setup, [choicesOf({}, "us", setup.serving)]);
    const started = log.events[1]!.find((event) => event.type === "RallyStarted")!;
    if (started.type !== "RallyStarted") throw new Error("no rally");
    const result = await resultRally(before, started.payload.plan);
    expect(timelineIssues(result.timeline)).toEqual([]);
    expect(result.landingS).toBeGreaterThan(3);
    const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
    const atServe = sampleTimeline(result.timeline, staged.timeline.durationS);
    const atAttack = sampleTimeline(result.timeline, result.plan.steps.find((step) => step.kind === "attack")!.t);
    expect(Math.max(...atServe.players.map((player, index) => Math.hypot(player.position.x - atAttack.players[index]!.position.x, player.position.z - atAttack.players[index]!.position.z)))).toBeGreaterThan(1);
    expect((result.timeline.events ?? []).map((event) => event.key)).toEqual(expect.arrayContaining(["rally.serve", "rally.receive", "rally.set", "rally.attack", "rally.point"]));
    expect(staged.timeline.players.length).toBe(setup.discipline === "indoor" ? 14 : 4);
    expect(new Set(staged.timeline.players.map((player) => player.team))).toEqual(new Set(["home", "away"]));
    expect(staged.timeline.players.some((player) => player.id === `home-${setup.role.toLowerCase()}`)).toBe(true);
    expect((staged.timeline.events ?? []).map((event) => event.key)).toEqual(expect.arrayContaining(["rally.serve"]));
  });
  it("is deterministic", async () => {
    const match = previewOfSetup(setups()[0]!);
    const draft: Draft = { serve: "serve-topspin", quality: "good", set: "quick", outcome: "blocked" };
    expect(await previewRally(match, draft)).toEqual(await previewRally(match, draft));
  });
  it.each(OUTCOMES.flatMap((outcome) => QUALITIES.map((quality) => [`${outcome} ${quality}`, outcome, quality] as const)))("scripts %s", async (_name, outcome, quality) => {
    const match = previewOfSetup({ discipline: "indoor", net: "men", role: "S", rotation: 4, serving: outcome === "ace" || outcome === "blocked" || outcome === "error", bestOf: 1 });
    const staged = await previewRally(match, { outcome, quality });
    expect(timelineIssues(staged.timeline)).toEqual([]);
    expect(staged.plan.landing.position.y).toBeLessThan(0.3);
  });
  it("shows the overlap guides only while we receive an indoor serve and labels everything with keys the bundles know", async () => {
    const receiving = await previewRally(previewOfSetup({ discipline: "indoor", net: "men", role: "S", rotation: 1, serving: false, bestOf: 1 }), {});
    expect(receiving.timeline.guides!.filter((guide) => guide.kind.startsWith("overlap")).length).toBe(7);
    expect((await previewRally(previewOfSetup({ discipline: "indoor", net: "men", role: "S", rotation: 1, serving: true, bestOf: 1 }), {})).timeline.guides).toEqual([]);
    expect((await previewRally(previewOfSetup({ discipline: "beach", net: "men", role: "P1", rotation: 1, serving: false, bestOf: 1 }), {})).timeline.guides).toEqual([]);
    const keys = [...(receiving.timeline.markers ?? []).map((marker) => marker.labelKey), ...(receiving.timeline.arrows ?? []).map((arrow) => arrow.labelKey), ...(receiving.timeline.guides ?? []).map((guide) => guide.labelKey), ...(receiving.timeline.events ?? []).map((event) => event.key)].filter((key): key is string => key !== undefined);
    expect(keys.length).toBeGreaterThan(10);
    expect(keys.filter((key) => !(key in BUNDLES.en))).toEqual([]);
  });
  it("marks the reader's next spot and path", async () => {
    const staged = await previewRally(previewOfSetup({ discipline: "indoor", net: "men", role: "OH1", rotation: 1, serving: false, bestOf: 1 }), {});
    expect(staged.timeline.markers!.map((marker) => marker.id)).toEqual(expect.arrayContaining(["your-target", "landing", "serve-spot"]));
    expect(staged.timeline.arrows!.map((arrow) => arrow.id)).toContain("your-path");
  });
  it("binds the preview to the winner the outcome implies", () => {
    expect(previewChoices({ outcome: "kill" }, false).winner).toBe("us");
    expect(previewChoices({ outcome: "kill" }, true).winner).toBe("them");
    expect(previewChoices({}, false)).toMatchObject({ attackOutcome: "dug", winner: "us" });
  });
});

describe("the result", () => {
  it("carries the point, the side-out and the walk to the next start after the landing", async () => {
    const setup: Setup = { discipline: "indoor", net: "men", role: "OH1", rotation: 3, serving: false, bestOf: 1 };
    const before = viewOf(startLog(setup));
    const log = await replayMatch(setup, [choicesOf({}, "us", false)]);
    const started = log.events[1]!.find((event) => event.type === "RallyStarted")!;
    if (started.type !== "RallyStarted") throw new Error("no rally");
    const staged = await resultRally(before, started.payload.plan);
    expect(timelineIssues(staged.timeline)).toEqual([]);
    expect(staged.landingS).toBeGreaterThan(2);
    expect(staged.timeline.durationS).toBeGreaterThan(staged.landingS + 1);
    const keys = (staged.timeline.events ?? []).filter((event) => event.timeS >= staged.landingS).map((event) => event.key);
    expect(keys).toEqual(expect.arrayContaining(["rally.point", "rally.side-out", "rally.rotated"]));
    expect(staged.timeline.arrows!.map((arrow) => arrow.id)).toContain("next-start");
  });
});

describe("a technique", () => {
  it.each(["indoor", "beach"] as const)("%s pancake meets a descending ball on the floor and rebounds", async (discipline) => {
    const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
    const technique = (await loadTechniques()).find(t => t.id === "dig-pancake")!;
    const timeline = techniqueTimeline(technique, discipline);
    const meet = timeline.events![0]!.timeS;
    const frame = sampleTimeline(timeline, meet);
    const height = frame.ball.position.y;
    expect(frame.players[0]!.clip).toBe("pancake");
    expect(frame.players[0]!.clipTimeS).toBeCloseTo(0.9, 6);
    expect(height - timeline.ball.radiusM!).toBeGreaterThan(0.018);
    expect(height - timeline.ball.radiusM!).toBeLessThan(0.065);
    expect(sampleTimeline(timeline, meet - 1 / 60).ball.position.y).toBeGreaterThan(height);
    expect(sampleTimeline(timeline, meet + 1 / 60).ball.position.y).toBeGreaterThan(height);
  });
  it("is a valid looping timeline in every discipline it belongs to, leaving the contact with the catalog's speed", async () => {
    const techniques = await loadTechniques();
    expect(techniques.length).toBeGreaterThan(20);
    for (const technique of techniques) for (const discipline of technique.discipline) {
      const timeline = techniqueTimeline(technique, discipline);
      expect(timelineIssues(timeline), `${technique.id} ${discipline}`).toEqual([]);
      const contact = timeline.events![0]!.timeS;
      const leaving = timeline.ball.keys.filter((key) => Math.abs(key.timeS - contact) < 1e-9).at(-1)!;
      const speed = Math.hypot(leaving.velocity?.x ?? 0, leaving.velocity?.y ?? 0, leaving.velocity?.z ?? 0);
      if (technique.id === "serve-underhand") {
        const first = timeline.players[0]!.keys[0]!;
        expect(first.clip).toBe("underhand-serve");
        expect(first.position.x).toBeLessThan(discipline === "beach" ? -8 : -9);
        expect(timeline.ball.keys[0]!.timeS).toBe(0);
        const across = timeline.ball.keys.find(key => key.position.x >= 0)!;
        expect(across.position.y - timeline.ball.radiusM!).toBeGreaterThan(2.43);
        expect(speed).toBeGreaterThanOrEqual(technique.launch.speed.min);
        expect(speed).toBeLessThanOrEqual(technique.launch.speed.max);
        continue;
      }
      expect(Math.abs(speed - (technique.launch.speed.min + technique.launch.speed.max) / 2), `${technique.id} ${discipline}`).toBeLessThan(0.5);
    }
  });
});

describe("directed technique flights", () => {
  it("clears the tape and lands in the named attack lane", async () => {
    for (const technique of (await loadTechniques()).filter(t => t.id.startsWith("attack-spike-"))) for (const discipline of technique.discipline) {
      const timeline = techniqueTimeline(technique, discipline);
      const keys = timeline.ball.keys.filter(k => k.timeS >= timeline.events![0]!.timeS);
      const crossing = keys.findIndex(k => k.position.x >= 0);
      const a = keys[crossing - 1]!.position, b = keys[crossing]!.position;
      const atNet = a.y + (b.y - a.y) * -a.x / (b.x - a.x);
      expect(atNet - timeline.ball.radiusM!).toBeGreaterThan(2.43);
      const bounce = keys.findIndex((k, i) => i > 0 && k.velocity!.y > 0 && keys[i - 1]!.velocity!.y < 0);
      const landing = keys[bounce]!.position;
      expect(landing.x).toBeGreaterThan(3);
      expect(landing.x).toBeLessThan(discipline === "beach" ? 8 : 9);
      expect(Math.abs(landing.z)).toBeLessThan(discipline === "beach" ? 4 : 4.5);
      if (technique.id.endsWith("line")) expect(Math.abs(landing.z - a.z)).toBeLessThan(0.7);
      else expect(landing.z).toBeGreaterThan(1);
    }
  });

  it("delivers the quick to the middle and the high outside to the pin", async () => {
    for (const technique of (await loadTechniques()).filter(t => ["set-hand-quick", "set-hand-high-outside"].includes(t.id))) for (const discipline of technique.discipline) {
      const timeline = techniqueTimeline(technique, discipline);
      const contact = timeline.events![0]!.timeS;
      const keys = timeline.ball.keys.filter(k => k.timeS >= contact);
      const end = keys.at(-1)!;
      expect(end.position.x).toBeGreaterThan(-1.1);
      expect(end.position.x).toBeLessThan(-0.3);
      expect(end.position.y).toBeGreaterThan(2.95);
      expect(end.position.y).toBeLessThan(3.55);
      if (technique.id.endsWith("quick")) {
        expect(end.timeS - contact).toBeLessThan(0.5);
        expect(Math.abs(end.position.z)).toBeLessThan(0.4);
      } else {
        expect(end.velocity!.y).toBeLessThan(0);
        const apex = Math.max(...keys.map(k => k.position.y));
        expect(apex).toBeGreaterThan(5);
        expect(apex).toBeLessThan(6);
        expect(Math.abs(end.position.z + (discipline === "beach" ? 3.5 : 4))).toBeLessThan(0.2);
      }
    }
  });
});

describe("double block demonstrations", () => {
  it.each([["block-double-read", "shuffle-left"], ["block-double-swing", "swing-block-close"]])("%s closes with %s", async (id, gait) => {
    const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
    const technique = (await loadTechniques()).find(t => t.id === id)!;
    const timeline = techniqueTimeline(technique, "indoor");
    expect(timeline.players.map(p => p.role)).toEqual(["oh1", "mb1"]);
    expect(timeline.players[1]!.keys.map(k => k.clip)).toContain(gait);
    const meet = timeline.events![0]!.timeS;
    const at = sampleTimeline(timeline, meet);
    const { renderSceneSvg } = await import("../../../🔨️modules/🖼️scene2d/🟦️.ts");
    const { TEXTS } = await import("../../../🧪️tests/🧰️scene-support/🧰️.ts");
    const board = renderSceneSvg(at, { texts: TEXTS, lang: "en" });
    for (const player of timeline.players) expect(board).toContain(`id="vb-player-${player.id}"`);
    const [outside, middle] = at.players;
    expect(outside!.clip).toBe(id.endsWith("swing") ? "swing-block-jump" : "block-jump");
    expect(middle!.clip).toBe(outside!.clip);
    expect(middle!.clipTimeS).toBeCloseTo(outside!.clipTimeS, 5);
    expect(middle!.position.z - outside!.position.z).toBeCloseTo(1.05, 5);
    for (let t = 0; t <= timeline.durationS; t += 1 / 60) {
      const [pin, closer] = sampleTimeline(timeline, t).players;
      expect(closer!.position.z - pin!.position.z).toBeGreaterThan(1);
      expect([pin!.facingRad, closer!.facingRad]).toEqual([0, 0]);
    }
    const before = sampleTimeline(timeline, meet - 0.06).ball.position;
    const after = sampleTimeline(timeline, meet + 0.06).ball.position;
    expect(before.x).toBeGreaterThan(at.ball.position.x);
    expect(after.x).toBeGreaterThan(at.ball.position.x);
    expect(at.ball.position.y - timeline.ball.radiusM!).toBeGreaterThan(2.43);
  });
});

describe("block rebounds", () => {
  it.each(["single", "double"])("uses the same ball centre relative to the shared indoor %s block contact pose", async count => {
    const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
    const techniques = await loadTechniques();
    const offsets = ["read", "swing"].map(style => {
      const timeline = techniqueTimeline(techniques.find(t => t.id === `block-${count}-${style}`)!, "indoor");
      const at = sampleTimeline(timeline, timeline.events![0]!.timeS);
      return at.ball.position.x - at.players[0]!.position.x;
    });
    expect(Math.abs(offsets[0]! - offsets[1]!)).toBeLessThan(0.0001);
  });
  it("clears the men's tape in both directions and lands inside the attacking court", async () => {
    const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
    for (const technique of (await loadTechniques()).filter(t => t.family === "block")) for (const discipline of technique.discipline) {
      const timeline = techniqueTimeline(technique, discipline), meet = timeline.events![0]!.timeS, radius = timeline.ball.radiusM!;
      let crossings = 0, prior = sampleTimeline(timeline, meet - 0.24).ball.position, landed = false;
      for (let t = meet - 0.238; t < timeline.durationS; t += 0.002) {
        const p = sampleTimeline(timeline, t).ball.position;
        if (p.x * prior.x < 0) crossings++;
        if (Math.abs(p.x) < radius) expect(p.y - Math.sqrt(radius * radius - p.x * p.x)).toBeGreaterThan(2.43);
        if (t > meet && p.y < radius + 0.01) {
          expect(p.x).toBeGreaterThan(0);
          expect(p.x).toBeLessThan(discipline === "beach" ? 8 : 9);
          expect(Math.abs(p.z)).toBeLessThan(discipline === "beach" ? 4 : 4.5);
          landed = true;
          break;
        }
        prior = p;
      }
      expect(crossings).toBe(2);
      expect(landed).toBe(true);
    }
  });
});

describe("single block demonstrations", () => {
  for (const discipline of ["indoor", "beach"] as const) {
    it.each([["block-single-read", "shuffle-left"], ["block-single-swing", "swing-block-close"]])(`${discipline} %s moves with %s`, async (id, gait) => {
      const { sampleTimeline } = await import("../../../🔨️modules/🎞️snapshot/🟦️.ts");
      const technique = (await loadTechniques()).find(t => t.id === id)!;
      const timeline = techniqueTimeline(technique, discipline);
      expect(timeline.players.map(p => p.role)).toEqual([discipline === "indoor" ? "mb1" : "p2"]);
      const keys = timeline.players[0]!.keys;
      const closing = keys.find(k => k.clip === gait)!;
      const jump = id.endsWith("swing") ? "swing-block-jump" : "block-jump";
      const plant = keys.find(k => k.clip === jump)!;
      expect(closing).toBeDefined();
      const travel = closing.position.z - plant.position.z;
      expect(travel).toBeGreaterThan(gait === "shuffle-left" ? 1 : 2.5);
      expect(travel).toBeLessThan(gait === "shuffle-left" ? 1.5 : 3.2);
      const meet = timeline.events![0]!.timeS;
      const frame = sampleTimeline(timeline, meet);
      expect(frame.players[0]!.facingRad).toBe(0);
      expect(frame.players[0]!.clip).toBe(jump);
      expect(frame.ball.position.y - timeline.ball.radiusM!).toBeGreaterThan(2.43);
      for (const t of [meet - 0.06, meet + 0.06]) expect(sampleTimeline(timeline, t).ball.position.x).toBeGreaterThan(frame.ball.position.x);
    });
  }
});
