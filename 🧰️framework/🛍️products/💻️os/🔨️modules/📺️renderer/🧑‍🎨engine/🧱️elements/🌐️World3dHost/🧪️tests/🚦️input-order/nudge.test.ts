/** 🐾️ Arrow keys move the selection by the grid step, Shift by ten, and a run of them is one edit. */
import { DatabaseSync } from "node:sqlite";
import Ajv from "ajv";
import { describe, expect, it, vi } from "vitest";
import { createNudgeBurstV1, editorBindsKeyV1, worldNudgeDeltaV1, worldKeyboardEligibleV1, routeWorldViewportKeyV1 } from "../../⌨️keyboard/🟦️.ts";

import { captureEditorSurfaceOwner, isEditorControlTarget } from "../../../⌨️editor-input/🟦️.ts";
import cases from "./nudge-arbitration.json";
import chords from "../../⌨️keyboard/🧪️tests/🔣️.json";
import ownership from "./nudge-ownership.json";
import ownershipSchema from "./nudge-ownership.schema.json";

describe("nudge", () => {
  it("steps along the ground axes", () => {
    expect(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "a"].map((key) => worldNudgeDeltaV1(key, false, 0.5))).toEqual([[-0.5, 0, 0], [0.5, 0, 0], [0, 0.5, 0], [0, -0.5, 0], null]);
    expect(worldNudgeDeltaV1("ArrowRight", true)).toEqual([10, 0, 0]);
  });

  it("sends a burst once", () => {
    vi.useFakeTimers();
    const sent: unknown[] = [];
    const burst = createNudgeBurstV1<string>((target, delta) => sent.push([target, delta]));
    for (let i = 0; i < 3; i++) {
      burst.add("box", [1, 0, 0]);
      vi.advanceTimersByTime(100);
    }
    vi.advanceTimersByTime(400);
    burst.add("box", [1, 0, 0]);
    burst.add("other", [0, 1, 0]);
    burst.flush();
    burst.add("other", [10, 0, 0]);
    burst.cancel();
    vi.advanceTimersByTime(400);
    expect(sent).toEqual([["box", [3, 0, 0]], ["box", [1, 0, 0]], ["other", [0, 1, 0]]]);
    vi.useRealTimers();
  });
});

it("does not nudge for a bound, consumed or composing arrow", () => {
  for (const row of cases) expect(worldKeyboardEligibleV1(row)).toBe(row.eligible);
  const event = { key: "ArrowRight", ctrlKey: false, metaKey: false, shiftKey: false, altKey: false };
  const bindings = [{ keys: "arrowright", action: { action: "fixture.action" } }];
  const bound = editorBindsKeyV1(event, bindings, new Map());
  expect(bound).toBe(true);
  expect(worldKeyboardEligibleV1({ bound, prevented: false, composing: false })).toBe(false);
  expect(editorBindsKeyV1(event, [], new Map())).toBe(false);
});

it("routes the same surface keys as the neutral editor, camera and nudge corpus", () => {
  expect(new Ajv().validate(ownershipSchema, ownership)).toBe(true);
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("SELECT CASE WHEN ? THEN 'editor' WHEN ? AND ? AND ? AND NOT ? AND NOT ? AND ? LIKE 'Arrow%' THEN 'nudge' WHEN ? AND NOT ? AND (? LIKE 'Arrow%' OR ? IN ('+', '=', '-')) THEN 'camera' ELSE 'none' END AS owner");
  const viewport = document.createElement("div");
  const child = viewport.appendChild(document.createElement("button"));
  child.append(document.createElement("canvas"));
  for (const row of ownership) {
    const target: HTMLElement = row.surface ? viewport : child;
    let owner = "none";
    target.addEventListener("keydown", event => {
      const bound = editorBindsKeyV1(event, chords.bindings, new Map(Object.entries(row.overrides ?? {})));
      expect(bound).toBe(row.bound);
      owner = routeWorldViewportKeyV1(event, viewport, null, bound, row.selected && row.interactive && !row.component).kind;
    }, { once: true });
    target.dispatchEvent(new KeyboardEvent("keydown", { key: row.key, shiftKey: row.shift, ctrlKey: row.ctrl, cancelable: true }));
    const independent = oracle.get(Number(row.bound), Number(row.surface), Number(row.selected), Number(row.interactive), Number(!!row.component), Number(!!row.ctrl), row.key, Number(row.surface), Number(!!row.ctrl), row.key, row.key);
    expect(independent?.owner, row.name).toBe(row.owner);
    expect(owner, row.name).toBe(row.owner);
  }
  expect(isEditorControlTarget(child.firstElementChild, viewport)).toBe(true);
});

it("accepts only the live scene canvas and its immediate wrapper", () => {
  const viewport = document.createElement("div");
  const wrapper = viewport.appendChild(document.createElement("div"));
  const canvas = wrapper.appendChild(document.createElement("canvas"));
  const nested = viewport.appendChild(document.createElement("button")).appendChild(document.createElement("canvas"));
  const route = (target: HTMLElement, modifiers: KeyboardEventInit = {}) => {
    let owner = "";
    target.addEventListener("keydown", event => { owner = routeWorldViewportKeyV1(event, viewport, canvas, false, true).kind; }, { once: true });
    target.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", ...modifiers }));
    return owner;
  };
  expect(route(canvas)).toBe("nudge");
  expect(route(wrapper, { altKey: true })).toBe("camera");
  expect(route(nested)).toBe("none");
  expect(route(canvas, { isComposing: true })).toBe("none");
  wrapper.remove();
  expect(route(canvas)).toBe("none");
});

it("retires the burst when the same viewport element is assigned to another pane", () => {
  vi.useFakeTimers();
  const viewport = document.body.appendChild(document.createElement("div"));
  viewport.dataset.windowInstanceId = "first";
  const send = vi.fn();
  try {
    const old = createNudgeBurstV1(send, captureEditorSurfaceOwner(viewport, viewport));
    old.add("same-selection", [1, 0, 0]);
    viewport.dataset.windowInstanceId = "replacement";
    vi.runAllTimers();
    expect(send).toHaveBeenCalledTimes(0);
    const current = createNudgeBurstV1(send, captureEditorSurfaceOwner(viewport, viewport));
    current.add("same-selection", [0, 1, 0]);
    vi.runAllTimers();
    expect(send).toHaveBeenCalledExactlyOnceWith("same-selection", [0, 1, 0]);
    current.add("same-selection", [0, 1, 0]);
    viewport.remove();
    current.flush();
    expect(send).toHaveBeenCalledTimes(1);
  } finally { viewport.remove(); vi.useRealTimers(); }
});
