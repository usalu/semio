import Ajv from "ajv";
import { expect, test } from "vitest";
import fixture from "./select-proof-gap.json";
const { documentControlContext } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/🟦️.ts");

test("opted-in single select carries its exact draft generation", () => {
  const binding = { trigger: "change", action: { scope: "forms", name: "setTryValue" }, args: { key: fixture.field, windowId: fixture.window, windowKindId: fixture.kind, operation: "selectRef", inputGeneration: null } };
  const record = { id: 1, key: "forms-try.pet.select", disabled: false, component: { type: "select", value: "" }, bindings: [binding] };
  const emitted: unknown[] = [];
  const store = { getState: () => ({ surface: "s", revision: 1 }), getNodeSnapshot: () => record, subscribeRevision: () => () => {}, buildIntent: (_record: unknown, chosen: unknown) => chosen };
  const context = documentControlContext({ store: store as never, onIntent: value => { emitted.push(value); } });
  context.controls.dispatch(record as never, "change" as never, fixture.choice as never, () => fixture.generation);
  const actual = (emitted[0] as typeof binding).args.inputGeneration;
  expect(actual).toBe(fixture.expectedGeneration);
  expect(new Ajv().validate({ const: fixture.expectedGeneration }, actual)).toBe(true);
});

test("other change controls and unmarked selections cannot mint proof", () => {
  for (const [type, marked] of [["input", true], ["select", false]] as const) {
    const args = { key: fixture.field, windowId: fixture.window, windowKindId: fixture.kind, ...(marked ? { inputGeneration: null } : {}) };
    const binding = { trigger: "change", action: { scope: "forms", name: "setTryValue" }, args };
    const record = { id: 1, key: "control", disabled: false, component: { type, value: "" }, bindings: [binding] };
    const emitted: unknown[] = [];
    const store = { getState: () => ({ surface: "s", revision: 1 }), getNodeSnapshot: () => record, subscribeRevision: () => () => {}, buildIntent: (_record: unknown, chosen: unknown) => chosen };
    const context = documentControlContext({ store: store as never, onIntent: value => { emitted.push(value); } });
    context.controls.dispatch(record as never, "change" as never, fixture.choice as never, () => fixture.generation);
    expect((emitted[0] as typeof binding).args).toEqual(args);
  }
});
