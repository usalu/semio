/** 🎬️ Cast time to frame: hand-authored vectors, the exporter schedule, and sequential versus seeked playback; numpy (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🎬️playback-clock/🔣️.json — the vectors
 * @see https://numpy.org/doc/stable/reference/generated/numpy.floor.html
 */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { playbackFrame, type Playback } from "../../🔨️modules/🎞️animation/🟦️.ts";
import { frameSchedule } from "../../🔨️modules/📤️export/🎞️frames/🟦️.ts";
import { thinned } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";

type Vectors = {
  playback: (Playback & { name: string; samples: { t: number; frame: number }[] })[];
  schedules: { durationS: number; loop: boolean; fps: number; count: number; exportFps: number }[];
};
const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🎬️playback-clock/🔣️.json", import.meta.url), "utf8")) as Vectors;
const digits = (value: number): number => Number(value.toPrecision(12));
const close = (a: number, b: number, tolerance: number): boolean => Math.abs(a - b) <= tolerance;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "authored-frames": {
      subject: () => ({
        projection: fixture.playback.map(({ name, samples, ...playback }) => ({
          name,
          frames: samples.map(({ t, frame }) => {
            const shown = playbackFrame(t, playback);
            assert.equal(shown, frame, `${name} at ${t}`);
            return shown;
          }),
        })),
      }),
    },
    "export-roundtrip": {
      subject: () => ({
        projection: fixture.schedules.map((row) => {
          const schedule = thinned(frameSchedule({ durationS: row.durationS, loop: row.loop }, row.fps));
          assert.equal(schedule.count, row.count);
          assert.ok(close(schedule.fps, row.exportFps, 1e-12));
          const playback = { fps: schedule.fps, count: schedule.count, durationS: schedule.durationS, loop: schedule.loop };
          schedule.times.forEach((time, n) => assert.equal(playbackFrame(time, playback), n, `${row.durationS} s frame ${n}`));
          const end = row.loop ? playbackFrame(row.durationS, playback) : playbackFrame(row.durationS * 3, playback);
          assert.equal(end, row.loop ? 0 : row.count - 1);
          return { durationS: row.durationS, count: schedule.count, fps: digits(schedule.fps), identity: true, end };
        }),
      }),
    },
    "raw-and-cast-interval": {
      subject: () => ({
        projection: fixture.schedules
          .filter((row) => row.durationS < 10)
          .map((row) => {
            const raw = frameSchedule(row, row.fps);
            const cast = thinned(raw);
            assert.equal(raw.count, row.count);
            assert.ok(close(raw.fps, row.exportFps, 1e-12));
            assert.deepEqual(cast.times, raw.times);
            const intervals = raw.loop ? raw.count : raw.count - 1;
            raw.times.forEach((time, index) => assert.ok(close(time, (row.durationS * index) / intervals, 1e-12)));
            if (!row.loop) assert.ok(close(raw.times.at(-1)!, row.durationS, 1e-12));
            else assert.equal(playbackFrame(row.durationS, raw), 0);
            return { durationS: row.durationS, count: raw.count, fps: digits(raw.fps), castEqualsRaw: true, evenlySpaced: true, endsOnDuration: row.loop ? false : true, wrapsToZero: row.loop ? true : false };
          }),
      }),
    },
    "pure-clock": {
      subject: () => ({
        projection: fixture.playback.map(({ name, samples: _, ...playback }) => {
          const seeked = Array.from({ length: 400 }, (_, i) => playbackFrame(i / 24, playback));
          const stepped: number[] = [];
          for (let i = 0, clock = 0; i < 400; i += 1, clock += 1 / 24) stepped.push(playbackFrame(clock, playback));
          assert.deepEqual(stepped, seeked, name);
          return { name, equal: true, last: seeked.at(-1) };
        }),
      }),
    },
  },
});
