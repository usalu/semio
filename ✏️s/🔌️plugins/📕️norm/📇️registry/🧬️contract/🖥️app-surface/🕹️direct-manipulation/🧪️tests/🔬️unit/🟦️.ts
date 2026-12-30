/** 🎯️ Pointer and keyboard gestures replay the same language-neutral statechart. */
import { expect, test } from "bun:test";
import fixture from "../../../../🧪️tests/🧫️fixtures/🎯️grip-keyboard/🔣️.json" with { type: "json" };
import type { Handle } from "../../../../../../🎬️structural-scene/🧬️schema/🟦️.ts";
import rest from "../../../../🧪️tests/🧫️fixtures/📌️rest-parameter/🔣️.json" with { type: "json" };
import { HandleDragToolV1, restParameterV1, type DragEventV1, type DragStateV1 } from "../../🛠️handle-drag-tool/🟦️.ts";

type HandleRow = (typeof fixture.handles)[keyof typeof fixture.handles];

function makeHandle(row: HandleRow): Handle {
  const axis = { x: 1, y: 0, z: 0 };
  const label = { en: row.id, de: row.id };
  return {
    id: row.id, accessibleName: label, entity: { kind: "member", id: "a", path: "beams[id=a]" },
    anchor: { x: 0, y: 0, z: 0 }, grip: "arrow", snap: row.snap,
    kind: row.kind === "choiceStepper" ? { kind: "choiceStepper" } : { kind: "scalarAlong", data: { axis } },
    limits: row.limits && { min: row.limits[0]!, max: row.limits[1]! },
    writes: row.writes.map(({ path, unit, base, k, quantise }) => ({
      path, unit, map: { base, k },
      quantise: !quantise ? null : "step" in quantise ? { kind: "round", data: { step: quantise.step } }
        : { kind: "token", data: { tokens: quantise.tokens.map(token => ({ token, label: { en: token, de: token } })) } },
    })),
  };
}

interface EventRow {
  type: string;
  direction?: number;
  shift?: boolean;
  alt?: boolean;
  ctrl?: boolean;
  s?: number;
  handle?: string | null;
  char?: string;
  reason?: string;
}

function event(row: EventRow): DragEventV1 {
  const modifiers = { shift: !!row.shift, alt: !!row.alt, ctrl: !!row.ctrl };
  switch (row.type) {
    case "nudge": return { kind: "nudge", direction: row.direction!, modifiers };
    case "move": return { kind: "move", s: row.s!, modifiers };
    case "hover": return { kind: "hover", handle: row.handle ?? null, s: row.s! };
    case "press": return { kind: "press", handle: row.handle!, s: row.s! };
    case "entry": return { kind: "entry", char: row.char! };
    case "backspace": return { kind: "entryBackspace" };
    case "commit": case "release": return { kind: row.type };
    case "abort":
      if (row.reason === "escape" || row.reason === "blur" || row.reason === "captureLost" || row.reason === "retired") return { kind: "abort", reason: row.reason };
  }
  throw Error(`Unknown fixture event ${JSON.stringify(row)}`);
}

for (const row of fixture.statechart) {
  test(row.id, () => {
    const handle = makeHandle(fixture.handles[row.handle as keyof typeof fixture.handles]);
    const tool = new HandleDragToolV1([handle]);
    let state: DragStateV1 = row.start.state === "idle" ? { kind: "idle" } : { kind: "hover", handle: handle.id, s: row.start.s! };
    for (const step of row.events) {
      const [next, effect] = tool.step(state, event(step));
      state = next;
      const expected = step.expect;
      expect<string>(state.kind).toBe(expected.state);
      expect<string>(effect.kind).toBe(expected.effect);
      for (const key of ["s", "origin"] as const) {
        if (key in expected) expect(Reflect.get(state, key)).toBeCloseTo(Reflect.get(expected, key), 10);
      }
      if ("entry" in expected) expect(Reflect.get(state, "entry")).toBe(expected.entry);
      if ("writes" in expected && expected.writes) {
        if (effect.kind !== "preview" && effect.kind !== "commit") throw Error("Expected handle writes");
        const writes = Object.fromEntries(effect.writes.map(write => [write.path, write.value]));
        expect(Object.keys(writes).sort()).toEqual(Object.keys(expected.writes).sort());
        for (const [path, value] of Object.entries(expected.writes)) {
          if (typeof value === "number") expect(writes[path]).toBeCloseTo(value, 10);
          else expect(writes[path]).toBe(value);
        }
      }
    }
  });
}

for (const row of fixture.rests) {
  test(`rests at the current value: ${row.name}`, () => {
    const axis = row.kind === "angular" ? { x: 0, y: 0, z: 1 } : { x: 1, y: 0, z: 0 };
    const quantise = !row.quantise ? null : "tokens" in row.quantise ? { kind: "token" as const, data: { tokens: row.quantise.tokens.map(token => ({ token, label: { en: token, de: token } })) } } : { kind: "int" as const };
    const kind = { kind: row.kind, data: row.kind === "angular" ? { axis, centre: { x: 0, y: 0, z: 0 } } : row.kind === "faceOffset" ? { normal: axis } : { axis } } as Handle["kind"];
    const handle: Handle = { ...makeHandle(fixture.handles["length"]), kind, anchor: { x: row.anchor[0]!, y: row.anchor[1]!, z: row.anchor[2]! }, writes: [{ path: "beams[id=a].v", unit: "m", map: { base: row.base, k: row.k }, quantise }] };
    expect(restParameterV1(handle, row.value ?? undefined)).toBeCloseTo(row.expect, 12);
  });
}

test("a handle rests at the value the document holds as the shared cases say", () => {
  for (const row of rest.cases) expect(restParameterV1(row.handle as unknown as Handle, (row as { value?: unknown }).value), row.name).toBeCloseTo(row.expected, 9);
});
