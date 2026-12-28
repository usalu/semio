/** 🧪️ The canvas keyboard cursor: the step law against the language-agnostic fixture and against lattice lines of `d3-array`, the
 * rate of its speech, and the hook that binds it to a surface. */
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { ticks } from "d3-array";
import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🎯️keyboard-cursor/🔣️.json" with { type: "json" };
import { canvasKeyboardCursorRecordV1, canvasKeyboardCursorStepV1, createCanvasKeyboardAnnouncerV1, useCanvasKeyboardCursorV1, type CanvasKeyboardCursorV1 } from "../../🎯️keyboard-cursor/🟦️.tsx";
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";
import { canvasInteractionV1 } from "../../🧾️meta/🟦️.ts";
import metadata from "../🧫️fixtures/🎯️keyboard-cursor/meta.json" with { type: "json" };
import windows from "../🧫️fixtures/🎯️keyboard-cursor/windows.json" with { type: "json" };
import { canvasGestureFlagsV1, canvasFitKeyScopeV1, canvasSpaceHeldV1, trackCanvasSpaceV1 } from "../../🧭️navigation/🟦️.ts";

const size = fixture.size as unknown as readonly [number, number];

const recordOf = (meta: object, drafting = false, cycles = false) =>
  canvasKeyboardCursorRecordV1(JSON.stringify([{ role: "meta", utility: "pen", gesture: drafting, gestureCycle: cycles, keyboardCursor: { mode: "click", finish: "canvasCommitDraft", ...meta } }]))!;

const keyOf = (spec: string) => {
  const parts = spec.split("+").filter(Boolean);
  const key = spec === "+" ? "+" : parts.pop()!;
  return { key, shift: parts.includes("Shift"), alt: parts.includes("Alt"), repeat: parts.includes("Repeat") };
};

const expanded = (keys: readonly string[]) => keys.flatMap((spec) => {
  const [name, times = "1"] = spec.split("*");
  return Array.from({ length: Number(times) }, () => keyOf(name!));
});

const round = (value: number) => Math.round(value * 1e9) / 1e9 + 0;

describe("canvas keyboard cursor", () => {
  let carried: CanvasKeyboardCursorV1 | null = null;

  it.each(fixture.cases as readonly any[])("$name", (row) => {
    let camera = { ...row.camera };
    let held: CanvasKeyboardCursorV1 | null = row.continues ? carried : row.start ? { ...row.start, clicked: null, cycle: null } : null;
    let finished: string | null = null;
    const made: unknown[] = [];
    expanded(row.keys).forEach((key, index) => {
      const meta = { ...row.meta, ...(row.retarget?.[index] ? { targets: row.retarget[index] } : {}) };
      const step = canvasKeyboardCursorStepV1(recordOf(meta, row.gestureFrom !== undefined && index >= row.gestureFrom), held, key, { camera, size });
      expect(step, `${index} ${key.key}`).not.toBeNull();
      held = step!.cursor;
      finished = step!.finish ?? finished;
      if (step!.camera) camera = { ...camera, ...step!.camera };
      made.push(...step!.calls.map(([phase, x, y, extend]) => [phase, round(x), round(y), extend]));
    });
    carried = held;
    const cursor = held as CanvasKeyboardCursorV1 | null;
    expect({ cursor: cursor && { x: round(cursor.x), y: round(cursor.y), down: cursor.down }, calls: made, finish: finished, camera: [round(camera.x), round(camera.y)] })
      .toEqual({ cursor: row.cursor, calls: row.calls, finish: row.finish, camera: row.cameraAfter });
  });

  it.each(fixture.ignored as readonly any[])("leaves $name to the app", (row) => {
    const state = row.shown ? { x: 0, y: 0, down: false, clicked: null, cycle: null } : null;
    expect(canvasKeyboardCursorStepV1(recordOf(row.meta, row.drafting, row.cycles), state, keyOf(row.key), { camera: { x: 0, y: 0, zoom: 100 }, size })).toBeNull();
  });

  it("asks for nothing without a well-formed record", () => {
    expect(canvasKeyboardCursorRecordV1('[{"role":"meta","utility":"selectDirect"}]')).toBeNull();
    expect(canvasKeyboardCursorRecordV1('[{"role":"meta","keyboardCursor":{"mode":"hover"}}]')).toBeNull();
    expect(canvasKeyboardCursorRecordV1("[")).toBeNull();
  });

  it("lands on the lattice lines an independent series and d3 give", () => {
    const series = Array.from({ length: 12 }, (_, index) => index - 5).flatMap((power) => [1, 2, 5].map((digit) => Number(`${digit}e${power}`)));
    const atLeast = (value: number) => series.find((entry) => entry >= value * (1 - 1e-9))!;
    let checked = 0;
    for (const zoom of [0.05, 0.8, 1, 3, 7, 32, 100, 437, 1000])
      for (const minimum of [0.001, 0.1, 0.25, 1, 50])
        for (const [modifier, factor] of [["", 1], ["Shift+", 10], ["Alt+", 0.1]] as const)
          for (const from of [-12.3456, -0.1, 0, 0.3, 7.77, 40])
            for (const [arrow, sign] of [["ArrowRight", 1], ["ArrowLeft", -1]] as const) {
              const base = atLeast(Math.max(8 / zoom, minimum));
              const stride = factor === 10 ? atLeast(base * 10) : factor === 1 ? base : atLeast(Math.max(base / 10, minimum));
              const first = Math.round(from / stride) - 3;
              const lines = ticks(first * stride, (first + 6) * stride, 6);
              const next = sign > 0 ? lines.find((line) => line > from + stride * 1e-6)! : lines.findLast((line) => line < from - stride * 1e-6)!;
              const step = canvasKeyboardCursorStepV1(recordOf({ step: { minimum } }), { x: from, y: 0, down: false, clicked: null, cycle: null }, keyOf(modifier + arrow), { camera: { x: from, y: 0, zoom }, size })!;
              expect(step.cursor!.x, `zoom ${zoom} minimum ${minimum} ${modifier}${arrow} from ${from}`).toBeCloseTo(next, 9);
              checked++;
            }
    expect(checked).toBe(9 * 5 * 3 * 6 * 2);
  });

  it.each(fixture.announcements as readonly any[])("speech: $name", ({ events, spoken }) => {
    vi.useFakeTimers({ now: 0 });
    const said: [number, string][] = [];
    const announcer = createCanvasKeyboardAnnouncerV1((text) => said.push([Date.now(), text]));
    for (const [at, verb, text] of events) {
      vi.advanceTimersByTime(at - Date.now());
      if (verb === "say") announcer.say(text);
      else if (verb === "hurry") announcer.hurry();
      else announcer.stop();
    }
    vi.advanceTimersByTime(5000);
    expect(said).toEqual(spoken);
    vi.useRealTimers();
  });
});

describe("the keyboard cursor bound to a surface", () => {
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    document.body.replaceChildren();
  });

  const layers = (meta: object, utility = "wall", gesture = false) => JSON.stringify([{ role: "meta", utility, gesture, keyboardCursor: { mode: "click", finish: "canvasCommitDraft", step: { minimum: 0.001 }, ...meta } }]);

  function harness(meta: object = {}) {
    const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 100 });
    const log: unknown[] = [];
    const pointer = {
      pointerDown: (x: number, y: number, _button: number, extend: boolean) => log.push(["down", x, y, extend, canvasSpaceHeldV1(surface)]),
      pointerMove: (x: number, y: number) => log.push(["move", x, y]),
      pointerUp: (x: number, y: number) => log.push(["up", x, y]),
      moveCamera: (next: { x: number; y: number; zoom: number }) => {
        log.push(["camera", next.x, next.y]);
        camera.current = next;
      },
    };
    function Canvas({ layersJson }: { layersJson: string }) {
      const cursor = useCanvasKeyboardCursorV1({ layersJson, camera, pointer: () => pointer, onFinish: (action) => log.push(["finish", action]) });
      return createElement("div", { tabIndex: 0, "data-surface": "", onKeyDown: cursor.onKeyDown }, cursor.crosshair);
    }
    const view = render(createElement(Canvas, { layersJson: layers(meta) }));
    const surface = view.container.querySelector<HTMLElement>("[data-surface]")!;
    surface.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON: () => ({}) });
    return {
      camera,
      surface,
      log,
      press: (key: string, init: KeyboardEventInit = {}) => fireEvent.keyDown(surface, { key, ...init }),
      update: (next: object, utility?: string, gesture?: boolean) => view.rerender(createElement(Canvas, { layersJson: layers(next, utility, gesture) })),
      crosshair: () => view.container.querySelector<HTMLElement>("[data-canvas-keyboard-cursor]"),
      spoken: () => document.querySelector("[data-semio-announcer]")?.textContent ?? "",
    };
  }

  it("draws the cursor at its world point and follows the camera", () => {
    const { camera, press, crosshair } = harness();
    press("ArrowRight");
    press("ArrowRight");
    expect(crosshair()!.style.left).toBe("calc(50% + 10px)");
    act(() => void (camera.current = { x: 1, y: 0, zoom: 100 }));
    expect(crosshair()!.style.left).toBe("calc(50% - 90px)");
  });

  it("pans the camera before it moves the pointer out of the view", () => {
    const { log, press } = harness();
    for (let index = 0; index < 6; index++) press("ArrowRight", { shiftKey: true });
    expect(log.slice(-2)).toEqual([["camera", 1, 0], ["move", 800, 300]]);
  });

  it("keeps the cursor and lifts its button when the tool changes", () => {
    const { log, press, update, crosshair } = harness();
    press("ArrowRight");
    press(" ");
    act(() => update({}, "door"));
    expect(crosshair()!.dataset.canvasKeyboardCursor).toBe("up");
    press("Enter");
    expect(log.slice(-2)).toEqual([["down", 400, 300, false, false], ["up", 400, 300]]);
  });

  it("presses with Space instead of panning with it", () => {
    const { log, press, surface } = harness();
    const release = trackCanvasSpaceV1(() => surface);
    press("ArrowRight");
    press(" ");
    expect(log.at(-1)).toEqual(["down", 400, 300, false, false]);
    release();
  });

  it("forgets the held button when it leaves Escape to the app", () => {
    const meta = { escape: "app", mode: "drag" };
    const { log, press, update } = harness(meta);
    press("ArrowRight");
    press("Enter");
    act(() => update(meta, "wall", true));
    expect(press("Escape")).toBe(true);
    press("Enter");
    expect(log.slice(-2).map((entry) => (entry as unknown[])[0])).toEqual(["down", "down"]);
  });

  it("speaks the app's announcement, at most once per 700 ms and at once after Enter", () => {
    vi.useFakeTimers();
    const { press, update, spoken } = harness({ announcement: "" });
    press("ArrowRight");
    act(() => update({ announcement: "Wall W-1, 4.00 m" }));
    expect(spoken()).toBe("");
    act(() => vi.advanceTimersByTime(700));
    expect(spoken()).toBe("Wall W-1, 4.00 m");
    press("Enter");
    act(() => update({ announcement: "Wall W-2" }));
    expect(spoken()).toBe("Wall W-2");
  });

  it("speaks world coordinates when the app has no words", () => {
    vi.useFakeTimers();
    const { press, spoken } = harness();
    press("ArrowRight");
    press("ArrowRight", { shiftKey: true });
    act(() => vi.advanceTimersByTime(700));
    expect(spoken()).toBe("x 1, y 0");
  });
});

describe("canvas keyboard ownership", () => {
  it.each(windows)("keeps pan and fit in the addressed canvas ($target, $active)", row => {
    const root = document.createElement("div");
    document.body.append(root);
    root.innerHTML = ["left", "right"].map(id => `<div data-slot="window" data-active="${id === row.active}"><div id="${id}"><canvas tabindex="0"></canvas><input><button></button></div></div>`).join("");
    const hosts = Array.from(root.querySelectorAll<HTMLElement>("[id]"));
    if (row.focus) root.querySelector<HTMLElement>(row.focus)!.focus();
    const release = hosts.map(host => trackCanvasSpaceV1(() => host));
    const target = row.target === "body" ? document.body : root.querySelector(row.target === "field" ? "input" : row.target === "button" ? "button" : `#${row.target} canvas`)!;
    const dispatch = (key: string, code: string, shiftKey = false) => {
      const event = new KeyboardEvent("keydown", { key, code, shiftKey, bubbles: true, cancelable: true, isComposing: row.composing });
      if (row.handled) event.preventDefault();
      target.dispatchEvent(event);
      return event;
    };
    try {
      dispatch(" ", "Space");
      const fit = dispatch("!", "Digit1", true);
      for (const host of hosts) {
        expect(canvasSpaceHeldV1(host.querySelector("canvas"))).toBe(host.id === row.owner);
        expect(canvasFitKeyScopeV1(fit, host)).toBe(host.id === row.owner ? "all" : null);
      }
      fireEvent.keyUp(document.body, { key: " " });
      expect(hosts.some(host => canvasSpaceHeldV1(host))).toBe(false);
    } finally {
      release.forEach(stop => stop());
      root.remove();
    }
  });
});

it("reads the same gesture from split picture metadata for the toolbar and keyboard cursor", () => {
  const json = JSON.stringify(metadata.layers);
  const cursor = canvasKeyboardCursorRecordV1(json);
  const flags = canvasGestureFlagsV1(json);
  expect(canvasInteractionV1(json)).toMatchObject(metadata.interaction);
  expect(canvasInteractionV1("[]")).toMatchObject(metadata.cleared);
  expect({ utility: cursor?.utility, mode: cursor?.mode, running: cursor?.drafting, cycle: cursor?.cycles }).toEqual(metadata.expected);
  expect(flags.running).toBe(cursor?.drafting);
  expect(flags.cycle).toBe(cursor?.cycles);
});
