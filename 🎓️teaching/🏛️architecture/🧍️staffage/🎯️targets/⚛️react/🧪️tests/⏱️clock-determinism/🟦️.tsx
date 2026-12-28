/** ⏱️ The clock is deterministic: elapsed-time accumulation, exact frame stepping, loops, reduced motion; two figures on one clock show one instant.
 * @see ./🥒️.feature — the scenarios */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { StaffageClock, StaffageFigure } from "@teaching/staffage-react";
import type { ClockScheduler } from "@teaching/staffage-react";
import { walker } from "../🧰️support/🧰️.ts";
import { useHeldTime } from "../../🔨️modules/⏱️clock/🟦️.ts";
import { travelledM } from "../../🔨️modules/📍️placed/🟦️.tsx";
import { defaultQuery, evaluateState, figureFrame, inlineSvg } from "../../🔨️modules/🧮️pipeline/🟦️.ts";
import { clipWindow } from "../../🔨️modules/🧮️pipeline/🎥️framing/🟦️.ts";
import { depictionOptions } from "../../🔨️modules/🧮️pipeline/🟦️.ts";

function manual(): ClockScheduler & { tick: (nowMs: number) => void } {
  let next: ((nowMs: number) => void) | null = null;
  return {
    request: (tick) => ((next = tick), 1),
    cancel: () => void (next = null),
    tick: (nowMs) => {
      const run = next;
      next = null;
      run?.(nowMs);
    },
  };
}

afterEach(cleanup);

describe("⏱️ clock", () => {
  it("accumulates elapsed time times rate and wraps loops", () => {
    const scheduler = manual();
    const clock = new StaffageClock({ scheduler, fps: 30, durationS: 1, playing: true, rate: 2, reducedMotion: false });
    scheduler.tick(1000);
    scheduler.tick(1250);
    expect(clock.timeS).toBeCloseTo(0.5, 12);
    scheduler.tick(1500);
    expect(clock.timeS).toBeCloseTo(0, 9);
    scheduler.tick(1750);
    expect(clock.timeS).toBeCloseTo(0.5, 9);
  });

  it("retains elapsed cycles while exposing a wrapped scrub phase", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, loop: true, playing: false, reducedMotion: false });
    clock.advance(2.25);
    expect(clock.state.timeS).toBeCloseTo(0.25, 12);
    expect(clock.state.absoluteTimeS).toBeCloseTo(2.25, 12);
    clock.setRate(-1);
    clock.advance(1.5);
    expect(clock.state.timeS).toBeCloseTo(0.75, 12);
    expect(clock.state.absoluteTimeS).toBeCloseTo(0.75, 12);
    clock.seek(0.5);
    expect(clock.state.absoluteTimeS).toBe(0.5);
    clock.setDuration(2.6);
    clock.seek(7 * 2.6);
    expect(clock.state.timeS).toBe(0);
    expect(clock.state.absoluteTimeS).toBe(7 * 2.6);
  });

  it("can inspect the final playhead frame without disabling looped playback", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, loop: true, playing: false, reducedMotion: true });
    clock.seekPlayhead(1);
    expect(clock.state).toMatchObject({ timeS: 1, absoluteTimeS: 1, frame: 30, loop: true, playing: false });
    clock.advance(0.1);
    expect(clock.timeS).toBeCloseTo(0.1);
  });

  it("carries an untracked lane by the native root displacement per loop", () => {
    const clip = walker.clips.find((candidate) => candidate.loop && candidate.rootMotion === "plant" && candidate.advanceM)!;
    const root = (timeS: number) => evaluateState(walker, { kind: "clip", clip: clip.id, timeS }).bones[walker.rig.root]!.origin.x;
    const delta = root(clip.durationS) - root(0);
    expect(travelledM(walker, { kind: "clip", clip: clip.id, timeS: clip.durationS * 2.5 })).toBeCloseTo(delta * 2, 9);
    expect(travelledM(walker, { kind: "clip", clip: clip.id, timeS: -clip.durationS })).toBeCloseTo(-delta, 9);
  });

  it("steps and seeks onto exact frames and clamps non-looping clips", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, loop: false, playing: false, reducedMotion: false });
    clock.step(3);
    expect(clock.timeS).toBe(3 / 30);
    clock.step(-5);
    expect(clock.timeS).toBe(0);
    clock.seek(7.5);
    expect(clock.timeS).toBe(1);
    clock.setLoop(true);
    clock.seek(1.25);
    expect(clock.timeS).toBeCloseTo(0.25, 12);
    clock.dispose();
  });

  it("replays the same wall-clock trace to the same state", () => {
    const run = () => {
      const scheduler = manual();
      const clock = new StaffageClock({ scheduler, fps: 24, durationS: 4, playing: true, reducedMotion: false });
      for (const now of [0, 16.7, 33.4, 50, 120, 121, 500]) scheduler.tick(now);
      return clock.state;
    };
    expect(run()).toEqual(run());
  });

  it("starts paused under reduced motion and plays only when asked", () => {
    const clock = new StaffageClock({ scheduler: manual(), reducedMotion: true });
    expect(clock.state.playing).toBe(false);
    clock.play();
    expect(clock.state.playing).toBe(true);
  });

  it("renders two figures on one clock at the identical instant", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, playing: false, reducedMotion: false });
    const props = { asset: walker, clock, scale: { denominator: 100 }, language: "en" as const, viewpoint: "elevation" as const, live: true };
    const { container } = render(
      <>
        <StaffageFigure {...props} view="dark-line" />
        <StaffageFigure {...props} view="light-solid" />
      </>,
    );
    const times = () => [...container.querySelectorAll("[data-staffage-figure]")].map((figure) => figure.getAttribute("data-time"));
    expect(new Set(times()).size).toBe(1);
    act(() => clock.seek(10 / 30));
    expect(new Set(times()).size).toBe(1);
    expect(Number(times()[0])).toBeCloseTo(10 / 30, 9);
    act(() => clock.step(5));
    expect(Number(times()[1])).toBeCloseTo(15 / 30, 9);
  });

  it("holds an idle figure on its last instant without re-rendering it, and catches up when it becomes active", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 10, playing: false, reducedMotion: false });
    let renders = 0;
    const Probe = ({ active }: { active: boolean }) => { renders++; return <span data-probe>{useHeldTime(clock, active)}</span>; };
    const { container, rerender } = render(<Probe active={false} />);
    const shown = () => Number(container.querySelector("[data-probe]")!.textContent);
    expect(shown()).toBe(0);
    const base = renders;
    act(() => { for (let frame = 1; frame <= 30; frame++) clock.step(1); });
    expect(renders).toBe(base);
    expect(shown()).toBe(0);
    rerender(<Probe active />);
    expect(shown()).toBeCloseTo(1, 9);
    act(() => clock.step(3));
    expect(shown()).toBeCloseTo(1.1, 9);
  });

  it("renders the exact endpoint when a non-looping clock reaches it inside a frame", () => {
    const vector = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../../🧫️fixtures/🎬️playback-clock/🔣️.json"), "utf8")).previewEndpoint;
    const scheduler = manual();
    const clock = new StaffageClock({ fps: vector.fps, durationS: vector.durationS, loop: false, scheduler, playing: true, reducedMotion: false });
    const Probe = () => <span data-probe>{useHeldTime(clock, true)}</span>;
    const { container } = render(<Probe />);
    const shown = () => Number(container.querySelector("[data-probe]")!.textContent);
    act(() => { scheduler.tick(0); scheduler.tick(vector.beforeS * 1000); });
    expect(shown()).toBeCloseTo(vector.beforeFrameTimeS, 12);
    act(() => scheduler.tick(vector.durationS * 1000));
    expect(shown()).toBeCloseTo(vector.durationS, 12);
    clock.dispose();
  });

  it("does not re-render a figure that shows a pose when the clock runs", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 10, playing: false, reducedMotion: false });
    const query = defaultQuery(walker, null);
    const props = { asset: walker, clock, query, scale: { denominator: 100 }, language: "en" as const, viewpoint: "elevation" as const, live: true, view: "dark-line" as const };
    const { container } = render(<StaffageFigure {...props} />);
    const before = container.innerHTML;
    act(() => clock.step(7));
    expect(container.innerHTML).toBe(before);
  });

  it("writes the markup of the frame it shows, byte for byte", () => {
    const clock = new StaffageClock({ fps: 30, durationS: 1, playing: false, reducedMotion: false });
    const request = { view: "dark-line" as const, style: "realistic" as const, scale: { denominator: 100 }, language: "en" as const, viewpoint: "elevation" as const };
    const { container } = render(<StaffageFigure asset={walker} clock={clock} live {...request} />);
    const ink = () => container.querySelector("[data-staffage-figure] > div")!.innerHTML;
    for (const frame of [0, 4, 9, 4]) {
      act(() => clock.seek(frame / 30));
      const query = { kind: "clip", clip: walker.presentation.defaultClip, timeS: frame / 30 } as const;
      const scene = figureFrame(walker, query, request).scene;
      const parsed = document.createElement("div");
      parsed.innerHTML = inlineSvg(scene, clipWindow(walker, query, depictionOptions(request)));
      expect(ink()).toBe(parsed.innerHTML);
    }
  });
});
