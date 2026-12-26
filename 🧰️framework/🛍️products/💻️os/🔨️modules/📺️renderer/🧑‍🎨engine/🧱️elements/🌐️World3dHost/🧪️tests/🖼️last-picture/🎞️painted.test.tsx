/** 🎞️ Law: a canvas that draws only on demand still says once that each set of instances was drawn, asks for a bounded number of frames, and then rests. */
// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { World3dPaintedProbe } from "../../🖼️last-picture/🪞️shown/🟦️.ts";

const canvas = vi.hoisted(() => ({ pending: false, asked: 0, draw: undefined as undefined | (() => void) }));
vi.mock("../../🎨️mesh-render/🟦️.tsx", () => {
  const invalidate = () => void ((canvas.pending = true), (canvas.asked += 1));
  return { useFrame: (draw: () => void) => void (canvas.draw = draw), useThree: (pick: (state: { invalidate: () => void }) => unknown) => pick({ invalidate }) };
});

/** The demand loop: it draws while somebody asked for a frame. */
const run = (): number => {
  let frames = 0;
  for (; canvas.pending && frames < 100; frames++) {
    canvas.pending = false;
    canvas.draw!();
  }
  return frames;
};

describe("painted probe", () => {
  afterEach(cleanup);

  it("reaches the painted word once per set of instances and then stops asking", () => {
    const painted: object[] = [];
    const first = ["a"], second = ["a", "b"];
    const view = render(<World3dPaintedProbe of={first} onPainted={(of) => painted.push(of)} />);
    expect(run()).toBe(3);
    expect(painted).toEqual([first]);
    view.rerender(<World3dPaintedProbe of={second} onPainted={(of) => painted.push(of)} />);
    expect(run()).toBe(3);
    expect(painted).toEqual([first, second]);
    const asked = canvas.asked;
    canvas.draw!();
    canvas.draw!();
    expect([canvas.asked, painted.length]).toEqual([asked, 2]);
  });
});
