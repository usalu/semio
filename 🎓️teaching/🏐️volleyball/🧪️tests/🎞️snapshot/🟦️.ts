/** 🎞️ The snapshot sampler: ball tracks equal scipy's CubicHermiteSpline and numpy.interp, yaw follows the shortest arc, clips crossfade, contacts cut the trail, scrubbing is order independent.
 * @see ./🐍️.py — the scipy and numpy oracle that writes `🧫️fixtures/🎞️snapshot/🔣️.json`
 * @see ./🥒️.feature — the language-agnostic specification */
// #region 🔌️Adapters
import { Quaternion, Vector3 } from "three";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters
import { describe, expect, it } from "vitest";
import { timelineIssues, type BallKey, type Timeline } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import { arc, ballPositionAt, locate, sampleTimeline } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
import { rallyFixture } from "../🧰️scene-support/🧰️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(resolve(here, "../../🧫️fixtures/🎞️snapshot/🔣️.json"), "utf8")) as {
  tracks: { hermite: boolean; keys: BallKey[]; probes: number[]; expected: number[][] }[];
  yaws: { from: number; to: number; u: number; expectedDelta: number; expectedYaw: number }[];
};

describe("ball track equals the oracles", () => {
  for (const [i, t] of fixture.tracks.entries()) {
    it(`track ${i} (${t.hermite ? "scipy CubicHermiteSpline" : "numpy.interp"})`, () => {
      t.probes.forEach((time, k) => {
        const p = ballPositionAt(t.keys, time), e = t.expected[k]!;
        expect(Math.abs(p.x - e[0]!)).toBeLessThan(1e-9);
        expect(Math.abs(p.y - e[1]!)).toBeLessThan(1e-9);
        expect(Math.abs(p.z - e[2]!)).toBeLessThan(1e-9);
      });
    });
  }
  it("yaw follows the shortest arc like numpy arctan2", () => {
    for (const c of fixture.yaws) {
      expect(Math.abs(arc(c.from, c.to) - c.expectedDelta)).toBeLessThan(1e-12);
      const t: Timeline = { schema: "semio.volleyball.timeline/v1", discipline: "indoor", durationS: 1, ball: { keys: [{ timeS: 0, position: { x: 0, y: 1, z: 0 }, angularVelocity: { x: 0, y: 0, z: 0 } }] }, players: [{ id: "p", team: "home", role: "s", keys: [{ timeS: 0, position: { x: 0, y: 0, z: 0 }, facingRad: c.from, clip: "a", clipTimeS: 0 }, { timeS: 1, position: { x: 0, y: 0, z: 0 }, facingRad: c.to, clip: "a", clipTimeS: 1 }] }] };
      expect(Math.abs(sampleTimeline(t, c.u).players[0]!.facingRad - c.expectedYaw)).toBeLessThan(1e-12);
    }
  });
});

describe("ball orientation", () => {
  it("integrates a constant axis exactly and preserves the incoming markings when the rally branches", () => {
    const key = (timeS: number, z: number): BallKey => ({ timeS, position: { x: 0, y: 1, z: 0 }, angularVelocity: { x: 0, y: 0, z } });
    const keys = [key(0, -2), key(1, 4), key(1, 12)];
    const preview = { ...rallyFixture(), ball: { keys } };
    const result = { ...preview, ball: { keys: [key(0, -2), key(1, 4), key(1, -8)] } };
    for (const t of [1, 0.3, 0, 0.7, 1]) {
      const q = sampleTimeline(preview, t).ball.orientation, angle = -2 * t + 3 * t * t;
      expect(q[2]).toBeCloseTo(Math.sin(angle / 2), 14);
      expect(q[3]).toBeCloseTo(Math.cos(angle / 2), 14);
      expect(sampleTimeline(result, t).ball.orientation).toEqual(q);
    }
    expect(sampleTimeline({ ...preview }, 1).ball.orientation).toBe(sampleTimeline(preview, 1).ball.orientation);
    expect(sampleTimeline(result, 1.1).ball.orientation).not.toEqual(sampleTimeline(preview, 1.1).ball.orientation);
  });
  it("integrates changing world axes, carries rotation through a contact and mirrors the markings", () => {
    const start = new Vector3(3, -8, 2), end = new Vector3(-5, 6, 9), outgoing = new Vector3(0, 0, -4);
    const key = (timeS: number, w: Vector3): BallKey => ({ timeS, position: { x: 0, y: 1, z: 0 }, angularVelocity: { x: w.x, y: w.y, z: w.z } });
    const keys = [key(0, start), key(1, end), key(1, outgoing)];
    const timeline = { ...rallyFixture(), ball: { keys } };
    const reflected = { ...timeline, ball: { keys: keys.map(({ timeS, angularVelocity: w }) => key(timeS, new Vector3(w.x, -w.y, -w.z))) } };
    for (const t of [1.35, 0, 1, 0.4, 1.35]) {
      const expected = new Quaternion(), n = 8192, dt = Math.min(t, 1) / n;
      for (let j = 0; j < n; j++) {
        const w = start.clone().lerp(end, (j + 0.5) * dt);
        expected.premultiply(new Quaternion().setFromAxisAngle(w.clone().normalize(), w.length() * dt));
      }
      if (t > 1) expected.premultiply(new Quaternion().setFromAxisAngle(outgoing.clone().normalize(), outgoing.length() * (t - 1)));
      const actual = new Quaternion().fromArray(sampleTimeline(timeline, t).ball.orientation);
      expect(actual.angleTo(expected.normalize())).toBeLessThan(1e-6);
      const mirror = new Quaternion().fromArray(sampleTimeline(reflected, t).ball.orientation);
      expect(mirror.angleTo(new Quaternion(actual.x, -actual.y, -actual.z, actual.w))).toBeLessThan(1e-7);
    }
  });
});

describe("sampling", () => {
  const timeline = rallyFixture();
  it("the fixture timeline is valid", () => {
    expect(timelineIssues(timeline)).toEqual([]);
    expect(timelineIssues({ ...timeline, ball: { keys: [] } })).toContain("ball: no keys");
  });
  it("locate finds the last key at or before a time", () => {
    const keys = [{ timeS: 0 }, { timeS: 1 }, { timeS: 1 }, { timeS: 2 }];
    expect(locate(keys, -1)).toBe(0);
    expect(locate(keys, 1)).toBe(2);
    expect(locate(keys, 5)).toBe(3);
  });
  it("positions interpolate between keys and hold outside", () => {
    expect(sampleTimeline(timeline, 1.5).players[0]!.position.x).toBeCloseTo(-6 + 0.6, 12);
    expect(sampleTimeline(timeline, -4).players[0]!.position.x).toBe(-6);
    expect(sampleTimeline(timeline, 99).players[0]!.position.x).toBe(-4);
  });
  it("a clip change crossfades from the previous clip and then settles", () => {
    const early = sampleTimeline(timeline, 2.05).players[0]!, later = sampleTimeline(timeline, 2.5).players[0]!;
    expect(early.clip).toBe("dribble");
    expect(early.blend?.clip).toBe("idle-breathing");
    expect(early.blend!.weight).toBeGreaterThan(0.5);
    expect(sampleTimeline(timeline, 2).players[0]!.blend!.weight).toBe(1);
    expect(later.blend).toBeUndefined();
    expect(later.clipTimeS).toBeCloseTo(0.5, 12);
  });
  it("clip rate scales the clip time", () => {
    const t: Timeline = { ...timeline, players: [{ ...timeline.players[0]!, keys: [{ ...timeline.players[0]!.keys[0]!, clipRate: 2 }, ...timeline.players[0]!.keys.slice(1)] }] };
    expect(sampleTimeline(t, 0.5).players[0]!.clipTimeS).toBeCloseTo(1, 12);
  });
  it("the selected player is highlighted and nobody else", () => {
    const s = sampleTimeline(timeline, 0, { selectedId: "h3" });
    expect(s.players.filter((p) => p.highlight === "selected").map((p) => p.id)).toEqual(["h3"]);
    expect(s.selectedId).toBe("h3");
  });
  it("the trail is newest first, evenly spaced and stops at a contact", () => {
    const s = sampleTimeline(timeline, 0.75, { trailCount: 10, trailStepS: 0.1 });
    expect(s.ball.trail.length).toBe(7);
    expect(s.ball.trail[0]).toEqual(ballPositionAt(timeline.ball.keys, 0.75 - 0.1));
    const after = sampleTimeline(timeline, 1.0, { trailCount: 10, trailStepS: 0.1 });
    expect(after.ball.trail.length).toBe(2);
    expect(sampleTimeline(timeline, 1.0).ball.trail).toEqual([]);
  });
  it("the contact is a jump: the later key holds from its time", () => {
    expect(sampleTimeline(timeline, 0.8).ball.angularVelocity.x).toBeCloseTo(5, 12);
    expect(sampleTimeline(timeline, 0.7999).ball.angularVelocity.x).toBeLessThan(1);
  });
  it("markers, arrows and guides show only inside their window", () => {
    expect(sampleTimeline(timeline, 1).markers.length).toBe(1);
    expect(sampleTimeline(timeline, 2.5).markers.length).toBe(0);
    expect(sampleTimeline(timeline, 2.5).arrows.length).toBe(2);
  });
  it("scrubbing backwards gives the same snapshot as playing forwards", () => {
    const forward = [0.3, 1.1, 2.4].map((t) => sampleTimeline(timeline, t, { selectedId: "h1", trailCount: 5 }));
    const backward = [2.4, 1.1, 0.3].map((t) => sampleTimeline(timeline, t, { selectedId: "h1", trailCount: 5 })).reverse();
    expect(JSON.stringify(backward)).toBe(JSON.stringify(forward));
  });
});
