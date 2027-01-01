import modifierGestures from "../🧫️fixtures/🎯️keyboard-cursor/modifier-gesture.json";
import {Box2, Vector2} from "three";
/** 🧪️ The canvas keyboard cursor: the step law against the language-agnostic fixture and against lattice lines of `d3-array`, the
 * rate of its speech, and the hook that binds it to a surface. */
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { ticks } from "d3-array";
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { DatabaseSync } from "node:sqlite";
import drawEscape from "../🧫️fixtures/🎯️keyboard-cursor/draw-escape.json" with { type: "json" };
import { createElement, useEffect } from "react";
import { cancelCapturedCanvasGestureV1 } from "../../🔶️scene/🟦️.tsx";
import capturedEscape from "../🧫️fixtures/🎯️keyboard-cursor/captured-escape.json" with { type: "json" };
import capturedEscapeSchema from "../🧫️fixtures/🎯️keyboard-cursor/captured-escape.schema.json" with { type: "json" };
import windowBlur from "../🧫️fixtures/🎯️keyboard-cursor/window-blur.json" with { type: "json" };
import windowBlurSchema from "../🧫️fixtures/🎯️keyboard-cursor/window-blur.schema.json" with { type: "json" };
import { afterEach, describe, expect, it, vi } from "vitest";
import fixture from "../🧫️fixtures/🎯️keyboard-cursor/🔣️.json" with { type: "json" };
import { canvasKeyboardCursorRecordV1, canvasKeyboardCursorStepV1, createCanvasKeyboardAnnouncerV1, useCanvasKeyboardCursorV1, type CanvasKeyboardCursorV1 } from "../../🎯️keyboard-cursor/🟦️.tsx";
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import { canvasInteractionV1 } from "../../🧾️meta/🟦️.ts";
import { useSceneState } from "../../🔶️scene/🟦️.tsx";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider } from "@semio-tech/ui-react";
import metadata from "../🧫️fixtures/🎯️keyboard-cursor/meta.json" with { type: "json" };
import windows from "../🧫️fixtures/🎯️keyboard-cursor/windows.json" with { type: "json" };
import { canvasGestureFlagsV1, canvasFitKeyScopeV1, canvasFitShortcutPolicyV1, canvasSpaceHeldV1, trackCanvasSpaceV1 } from "../../🧭️navigation/🟦️.ts";
import fitShortcuts from "../🧫️fixtures/fit-shortcuts.json" with { type: "json" };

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

const drawCursorMeta = () => {
  let directory = dirname(fileURLToPath(import.meta.url));
  while (!existsSync(join(directory, "✏️s", "🔌️plugins", "🖍️draw"))) { const parent=dirname(directory);if(parent===directory)throw new Error("Draw source root unavailable");directory=parent; }
  const source = readFileSync(join(directory,"✏️s","🔌️plugins","🖍️draw","🗿️artifacts","🖍️drawing","🏅️standards","🔖️1","🪆️subsets","✳️any","✏️editor","🎭️modes","✏️edit","🪟️windows","🖼️canvas","🦀️.rs"),"utf8");
  const metadata = /if\s+let\s+Some\(mode\)\s*=\s*keyboard_cursor_mode\(active_utility\)[\s\S]*?(?=let\s+selection_outline)/u.exec(source)?.[0];
  if (!metadata) throw new Error("Draw keyboard cursor metadata unavailable");
  const escape = /\("escape"\.to_string\(\),\s*DslValue::String\("([^"]+)"\.to_string\(\)\)\)/u.exec(metadata)?.[1];
  const finish = /\("finish"\.to_string\(\),\s*DslValue::String\("([^"]+)"\.to_string\(\)\)\)/u.exec(metadata)?.[1];
  const manifest = readFileSync(join(directory,"✏️s","🔌️plugins","🖍️draw","🗿️artifacts","🖍️drawing","🏅️standards","🔖️1","🪆️subsets","✳️any","✏️editor","🛂️manifest","🦀️.rs"),"utf8");
  return {mode:"click",...(escape === undefined ? {} : {escape}),finish,manifest};
};

it("Draw emits Escape ownership for keyboard drafts", () => {
  const meta = drawCursorMeta();
  expect([meta.escape,meta.finish]).toEqual([drawEscape.escape,drawEscape.finish]);
  expect(meta.manifest).toContain(`.keybinding("escape", "${drawEscape.action}")`);
});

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
      made.push(...step!.calls.map(([phase, x, y, shift, alt]) => [phase, round(x), round(y), shift, alt]));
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

  it("keeps Alt-arrow lattice ownership while allowing Alt-Enter only to release a held drag", () => {
    const state = {x: 0, y: 0, down: true, clicked: null, cycle: null};
    const view = {camera: {x: 0, y: 0, zoom: 1}, size};
    expect(canvasKeyboardCursorStepV1(recordOf({mode:"drag"}), state, keyOf("Alt+ArrowRight"), view)).toBeNull();
    const lattice = canvasKeyboardCursorStepV1(recordOf({mode:"drag",step:{minimum:1}}), state, keyOf("Alt+ArrowRight"), view)!;
    expect(lattice.cursor!.x).toBe(1);
    expect(lattice.calls[0]).toEqual(["move", 401, 300, false, true]);
    expect(canvasKeyboardCursorStepV1(recordOf({mode:"drag"}), state, keyOf("Alt+Enter"), view)!.calls[0]).toEqual(["up",400,300,false,true]);
    expect(canvasKeyboardCursorStepV1(recordOf({mode:"click"}), {...state,down:false}, keyOf("Alt+Enter"), view)).toBeNull();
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

  function harness(meta: object = {}, captureEscape = false) {
    const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 100 });
    const log: unknown[] = [];
    const pointer = {
      pointerDown: (x: number, y: number, _button: number, extend: boolean) => log.push(["down", x, y, extend, canvasSpaceHeldV1(surface)]),
      pointerMove: (x: number, y: number) => log.push(["move", x, y]),
      pointerUp: (x: number, y: number) => log.push(["up", x, y]),
      pointerInterrupted: () => log.push(["interrupt"]),
      moveCamera: (next: { x: number; y: number; zoom: number }) => {
        log.push(["camera", next.x, next.y]);
        camera.current = next;
      },
    };
    function Canvas({ layersJson }: { layersJson: string }) {
      const cursor = useCanvasKeyboardCursorV1({ layersJson, camera, pointer: () => pointer, onFinish: (action) => log.push(["finish", action]) });
      useEffect(() => {
        if (!captureEscape) return;
        const listener = (event: KeyboardEvent) => { if (event.key === "Escape") cancelCapturedCanvasGestureV1({ cancelGesture: () => { log.push(["cancel"]); return true; } }, cursor.cancelHeld, event); };
        window.addEventListener("keydown", listener, true); return () => window.removeEventListener("keydown", listener, true);
      }, []);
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

  it("interrupts one held keyboard gesture when the window loses focus", () => {
    expect(new Ajv().validate(windowBlurSchema, windowBlur)).toBe(true);
    const { log, press, crosshair } = harness({ mode: "drag", escape: "app" });
    press(windowBlur.keys[0]!); press(windowBlur.keys[1]!); expect(crosshair()!.dataset.canvasKeyboardCursor).toBe(windowBlur.states[0]);
    act(() => window.dispatchEvent(new Event("blur"))); expect(crosshair()!.dataset.canvasKeyboardCursor).toBe(windowBlur.states[1]);
    act(() => window.dispatchEvent(new Event("blur"))); press(windowBlur.keys[2]!); expect(crosshair()!.dataset.canvasKeyboardCursor).toBe(windowBlur.states[2]);
    const actions = log.map(entry => (entry as unknown[])[0]); expect(actions).toEqual(windowBlur.actions);
    using sqlite = new DatabaseSync(":memory:"); const expected = sqlite.prepare("select count(*) as n from json_each(?) where value='interrupt'").get(JSON.stringify(windowBlur.actions)) as { n: number };
    expect(actions.filter(action => action === "interrupt")).toHaveLength(expected.n);
  });

  it("interrupts only once when visibility and window blur both fire", () => {
    const { log, press, crosshair } = harness({ mode: "drag" }); press("ArrowRight"); press("Enter");
    const visibility = vi.spyOn(document, "visibilityState", "get").mockReturnValue("hidden");
    try { act(() => document.dispatchEvent(new Event("visibilitychange"))); act(() => window.dispatchEvent(new Event("blur")));
      expect(crosshair()!.dataset.canvasKeyboardCursor).toBe("up"); expect(log.filter(entry => (entry as unknown[])[0] === "interrupt")).toHaveLength(1);
    } finally { visibility.mockRestore(); }
  });

  it("settles the real pencil lane on keyboard window interruption", async () => {
    const meta = layers({ mode: "drag", step: undefined }, "pencil"), calls: Array<{ action: string; args: Record<string, unknown> }> = [];
    const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
    const session = new JsonLayersCanvasSession(() => meta, camera.current, () => {}, (action, args = {}) => { calls.push({ action, args }); });
    session.setSize(800, 600, 1);
    function Canvas() { const cursor = useCanvasKeyboardCursorV1({ layersJson: meta, camera, pointer: () => session, onFinish: () => {} }); return createElement("div", { tabIndex: 0, onKeyDown: cursor.onKeyDown }, cursor.crosshair); }
    const view = render(createElement(Canvas)), surface = view.container.firstElementChild as HTMLElement;
    surface.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON: () => ({}) });
    fireEvent.keyDown(surface, { key: "ArrowRight" }); fireEvent.keyDown(surface, { key: "Enter" }); fireEvent.keyDown(surface, { key: "ArrowRight" });
    const lane = session.gestureLane();
    if (!lane?.held) throw new Error("Missing keyboard gesture lane");
    expect(lane.held()).not.toBeNull(); act(() => window.dispatchEvent(new Event("blur")));
    expect(lane.held()).toBeNull(); await act(async () => { await Promise.resolve(); });
    expect(calls.filter(call => call.action === "canvasPointerUp")).toHaveLength(1);
    const end = calls.find(call => call.action === "canvasPointerUp")!; expect([end.args.x, end.args.y, end.args.cancelled]).toEqual([408, 300, false]);
  });

  it.each(["shapeRect", "selectDirect"])("settles a held keyboard pencil stroke when its tool changes to %s", async (utility) => {
    let meta = layers({ mode: "drag", step: undefined }, "pencil");
    const calls: Array<{ action: string; args: Record<string, unknown> }> = [];
    let release!: () => void;
    const pending = new Promise<void>(resolve => { release = resolve; });
    const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
    const session = new JsonLayersCanvasSession(() => meta, camera.current, () => {}, (action, args = {}) => {
      calls.push({ action, args });
      if (action === "canvasPointerDown") return pending;
    });
    session.setSize(800, 600, 1);
    function Canvas({ json }: { json: string }) {
      const cursor = useCanvasKeyboardCursorV1({ layersJson: json, camera, pointer: () => session, onFinish: () => {} });
      return createElement("div", { tabIndex: 0, onKeyDown: cursor.onKeyDown }, cursor.crosshair);
    }
    const view = render(createElement(Canvas, { json: meta })), surface = view.container.firstElementChild as HTMLElement;
    surface.getBoundingClientRect = () => ({ x: 0, y: 0, left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, toJSON: () => ({}) });
    fireEvent.keyDown(surface, { key: "ArrowRight" }); fireEvent.keyDown(surface, { key: "Enter" }); fireEvent.keyDown(surface, { key: "ArrowRight" });
    const lane = session.gestureLane();
    if (!lane?.held) throw new Error("Missing keyboard gesture lane");
    expect(lane.held()).not.toBeNull();
    meta = utility === "selectDirect" ? JSON.stringify([{ role: "meta", utility }]) : layers({ mode: "drag", step: undefined }, utility);
    act(() => view.rerender(createElement(Canvas, { json: meta })));
    expect(lane.held()).toBeNull();
    await act(async () => { release(); await pending; for (let i = 0; i < 10 && lane.pending(); i++) await Promise.resolve(); });
    const ends = calls.filter(call => call.action === "canvasPointerUp");
    expect(ends).toHaveLength(1);
    expect([ends[0]!.args.x, ends[0]!.args.y, ends[0]!.args.cancelled]).toEqual([408, 300, false]);
    expect(lane.pending()).toBe(false);
    if (utility === "shapeRect") {
      fireEvent.keyDown(surface, { key: "Enter" });
      expect(lane.activeGesture()).not.toBeNull();
      expect(calls.filter(call => call.action === "canvasPointerDown")).toHaveLength(2);
      fireEvent.keyDown(surface, { key: "Enter" });
      expect(lane.activeGesture()).toBeNull();
    }
  });

  it("does not interrupt a keyboard cursor that is merely hovering", () => {
    const { log, press } = harness({ mode: "drag" }); press("ArrowRight"); act(() => window.dispatchEvent(new Event("blur")));
    expect(log.map(entry => (entry as unknown[])[0])).toEqual(["move"]);
  });

  it("clears a held keyboard cursor when captured Escape cancels the session", () => {
    expect(new Ajv().validate(capturedEscapeSchema, capturedEscape)).toBe(true);
    const { log, press, crosshair } = harness({ mode: "drag", escape: "app" }, true);
    press(capturedEscape.keys[0]!); press(capturedEscape.keys[1]!);
    expect(crosshair()!.dataset.canvasKeyboardCursor).toBe(capturedEscape.states[0]);
    expect(press(capturedEscape.keys[2]!)).toBe(false);
    expect(crosshair()!.dataset.canvasKeyboardCursor).toBe(capturedEscape.states[1]);
    press(capturedEscape.keys[3]!); expect(crosshair()!.dataset.canvasKeyboardCursor).toBe(capturedEscape.states[2]);
    const actions = log.map(entry => (entry as unknown[])[0]); expect(actions).toEqual(capturedEscape.actions);
    using sqlite = new DatabaseSync(":memory:");
    const expected = sqlite.prepare("select count(*) as n from json_each(?) where value='down'").get(JSON.stringify(capturedEscape.actions)) as { n: number };
    expect(actions.filter(action => action === "down")).toHaveLength(expected.n);
  });

  it("leaves Escape alone when there is no held session gesture", () => {
    const cancel = vi.fn(), event = new KeyboardEvent("keydown", { key: "Escape", cancelable: true });
    expect(cancelCapturedCanvasGestureV1({ cancelGesture: () => false }, cancel, event)).toBe(false);
    expect(cancel).not.toHaveBeenCalled(); expect(event.defaultPrevented).toBe(false);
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

  it("lets Draw cancel a keyboard draft instead of committing it", () => {
    const {manifest: _manifest, ...meta} = drawCursorMeta();
    const { log, press, update } = harness(meta);
    const routed: string[] = [];const route = (event: KeyboardEvent) => { if (event.key === "Escape" && !event.defaultPrevented) routed.push(drawEscape.action); };
    document.addEventListener("keydown",route);
    try {
      press("ArrowRight");press("Enter");act(() => update(meta,"pen",true));
      expect(press("Escape")).toBe(true);
      expect(log.filter(entry => (entry as unknown[])[0] === "finish")).toEqual([]);
      using sqlite = new DatabaseSync(":memory:");
      const expected = sqlite.prepare("select case when ? = 'app' then ? else ? end as action").get(meta.escape ?? "finish",drawEscape.action,drawEscape.finish) as {action:string};
      expect(expected.action).toBe(drawEscape.action);expect(routed).toEqual([expected.action]);
    } finally { document.removeEventListener("keydown",route); }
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
  it.each(fitShortcuts)("leaves managed fit keys to the app ($name)", row => {
    const host = document.createElement("div");
    const canvas = document.createElement("canvas");
    host.append(canvas);
    document.body.append(host);
    try {
      const policy = canvasFitShortcutPolicyV1(new Map(Object.entries(row.declared)), new Map(Object.entries(row.effective)), "Linux");
      for (const [code, scope] of [["Digit1", "all"], ["Digit2", "selection"]] as const) {
        const event = new KeyboardEvent("keydown", { key: "!", code, shiftKey: true, bubbles: true });
        canvas.dispatchEvent(event);
        expect(canvasFitKeyScopeV1(event, host, policy)).toBe(row.expected[scope].managed ? null : scope);
      }
    } finally { host.remove(); }
  });
  it.each(windows)("keeps pan and fit in the addressed canvas ($target, $active)", row => {
    const root = document.createElement("div");
    document.body.append(root);
    root.innerHTML = ["left", "right"].map(id => `<div data-slot="window" data-active="${id === row.active}"><div id="${id}"><canvas tabindex="0"></canvas><input><button></button></div></div>`).join("");
    const hosts = Array.from(root.querySelectorAll<HTMLElement>("[id]"));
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


describe("keyboard and pointer modifier parity", () => {
  afterEach(() => cleanup());
  it.each(modifierGestures)("$name", async row => {
    const json = JSON.stringify([{role:"meta",utility:"shapeRect",hover:false,keyboardCursor:{mode:"drag",finish:null}}]);
    const camera=observedCameraRefV1({x:0,y:0,zoom:1});
    const actions: Array<{action:string;args:Record<string,unknown>}> = [];
    const session=new JsonLayersCanvasSession(() => json,camera.current,()=>{},(action,args={})=>{actions.push({action,args});});
    session.setSize(800,600,1);
    function Canvas(){const cursor=useCanvasKeyboardCursorV1({layersJson:json,camera,pointer:()=>session,onFinish:()=>{}});return createElement("div",{tabIndex:0,onKeyDown:cursor.onKeyDown},cursor.crosshair);}
    const view=render(createElement(Canvas)),surface=view.container.firstElementChild as HTMLElement;
    surface.getBoundingClientRect=()=>({x:0,y:0,left:0,top:0,right:800,bottom:600,width:800,height:600,toJSON:()=>({})});
    const gesture=()=>{const start=actions.findIndex(item=>item.action==="canvasPointerDown");return start<0?[]:actions.slice(start).filter(item=>item.action.startsWith("canvasPointer"));};
    let sent=0;
    for(const event of row.events){
      if("type" in event && event.type === "up") fireEvent.keyUp(surface,event); else fireEvent.keyDown(surface,event);
      if(event.key === "Enter" || event.key.startsWith("Arrow") && sent>0){
        sent++;await vi.waitFor(()=>expect(gesture().length).toBeGreaterThanOrEqual(sent));
      }
    }
    const actual=gesture().map(({action,args})=>({phase:action.replace("canvasPointer","").toLowerCase(),x:args.x,y:args.y,shift:args.shift,alt:args.alt}));
    expect(actual).toEqual(row.samples);
    const physical:Array<{action:string;args:Record<string,unknown>}> = [];
    const mouse=new JsonLayersCanvasSession(()=>json,camera.current,()=>{},(action,args={})=>{physical.push({action,args});});mouse.setSize(800,600,1);
    for(const [index,sample] of row.samples.entries()){const modifiers={shift:sample.shift,alt:sample.alt,ctrl:false,meta:false};
      if(sample.phase==="down")mouse.pointerDown(sample.x,sample.y,0,sample.shift,modifiers);else if(sample.phase==="move")mouse.pointerMove(sample.x,sample.y,modifiers);else mouse.pointerUp(sample.x,sample.y,modifiers);
      await vi.waitFor(()=>expect(physical.filter(item=>item.action.startsWith("canvasPointer")).length).toBe(index+1));
    }
    expect(physical.map(({action,args})=>({phase:action.replace("canvasPointer","").toLowerCase(),x:args.x,y:args.y,shift:args.shift,alt:args.alt}))).toEqual(actual);
    const first=row.samples[0]!,last=row.samples.at(-1)!,delta=new Vector2(last.x-first.x,last.y-first.y);
    if(last.shift){const side=Math.max(Math.abs(delta.x),Math.abs(delta.y));delta.set(Math.sign(delta.x||1)*side,Math.sign(delta.y||1)*side);}
    const origin=new Vector2(first.x-400,first.y-300),box=new Box2().setFromPoints([origin.clone().add(delta),last.alt?origin.clone().sub(delta):origin]);
    expect([box.min.x,box.min.y,box.max.x,box.max.y]).toEqual(row.bounds);
  });
});

it("updates the held keyboard preview on ordinary modifier keydown and keyup", async () => {
  const json=JSON.stringify([{role:"meta",utility:"shapeRect",keyboardCursor:{mode:"drag",finish:null}}]);
  const node={surfaceId:"plan",controllerId:"editor",canvas2d:{layersJson:json}};
  const calls:Array<{action:string;args:Record<string,unknown>}> = [];
  const scope=createShellScope({storage:createMemoryStoragePort(),initialLocale:"en"});
  function Canvas(){
    const state=useSceneState({node:node as Parameters<typeof useSceneState>[0]["node"],onAction:event=>{calls.push({action:event.action,args:(event.args??{}) as Record<string,unknown>});}});
    const cursor=useCanvasKeyboardCursorV1({layersJson:json,camera:state.cameraRef,pointer:()=>state.sessionRef.current,onFinish:()=>{}});
    useEffect(()=>{const session=state.sessionFactory();session.setSize(800,600,1);return ()=>session.detachGpu();},[]);
    return createElement("div",{ref:state.containerRef,tabIndex:0,onKeyDown:cursor.onKeyDown},cursor.crosshair);
  }
  vi.stubGlobal("ResizeObserver",class{observe(){} unobserve(){} disconnect(){}});
  try{
    const view=render(createElement(ShellScopeProvider,{scope,children:createElement(Canvas)})),surface=view.container.firstElementChild as HTMLElement;
    surface.getBoundingClientRect=()=>({x:0,y:0,left:0,top:0,right:800,bottom:600,width:800,height:600,toJSON:()=>({})});
    fireEvent.keyDown(surface,{key:"ArrowRight"});fireEvent.keyDown(surface,{key:"Enter"});
    await vi.waitFor(()=>expect(calls.some(call=>call.action==="canvasPointerDown")).toBe(true));
    let count=calls.filter(call=>call.action==="canvasPointerMove").length;
    for(const [type,key,shiftKey,altKey] of [["down","Shift",true,false],["up","Shift",false,false],["down","Alt",false,true],["up","Alt",false,false]] as const){
      if(type==="down")fireEvent.keyDown(surface,{key,shiftKey,altKey});else fireEvent.keyUp(surface,{key,shiftKey,altKey});
      count++;await vi.waitFor(()=>expect(calls.filter(call=>call.action==="canvasPointerMove")).toHaveLength(count));
      expect(calls.filter(call=>call.action==="canvasPointerMove").at(-1)!.args).toMatchObject({shift:shiftKey,alt:altKey});
    }
    fireEvent.keyDown(surface,{key:"Enter"});await vi.waitFor(()=>expect(calls.some(call=>call.action==="canvasPointerUp")).toBe(true));
  }finally{cleanup();vi.unstubAllGlobals();}
});
