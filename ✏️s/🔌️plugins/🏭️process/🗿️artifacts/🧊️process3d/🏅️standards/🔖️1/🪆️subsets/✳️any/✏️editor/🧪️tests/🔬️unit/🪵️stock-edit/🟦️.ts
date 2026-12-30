/** 🪵️ Independent oracle for the shared stock edit fixture: recomputes every inspector outcome, the edit sequence and every mutation outcome with plain arithmetic, so native and TypeScript agree on one language-agnostic file. */
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { cloneDeep, isEqual, last, set } from "lodash";

const fixture = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🪵️stock-edit.json", import.meta.url), "utf8"));

const outcome = { enum: ["applied", "no-op", "refused"] };
const row = (extra: object, required: string[]) => ({ type: "object", additionalProperties: false, required: ["name", ...required], properties: { name: { type: "string", minLength: 1 }, number: { type: "number" }, text: { type: "string" }, current: { const: true }, outcome, ...extra } });
const mutationRow = { type: "object", additionalProperties: false, required: ["name", "mutation", "status", "touches"], properties: { name: { type: "string" }, mutation: { type: "object" }, status: { enum: ["applied", "no-op", "rejected"] }, touches: { type: "array", items: { enum: ["stockPayload", "stockSolid", "stockPose"] } }, code: { type: "string" } } };
const schema = {
  type: "object",
  additionalProperties: false,
  required: ["baseWidth", "inspector", "sequence", "mutations"],
  properties: {
    baseWidth: { type: "number", exclusiveMinimum: 0 },
    inspector: {
      type: "object",
      additionalProperties: false,
      required: ["resize", "move"],
      properties: {
        resize: { type: "array", minItems: 10, items: row({}, ["outcome"]) },
        move: { type: "array", minItems: 8, items: row({ field: { type: "string" } }, ["field", "outcome"]) },
      },
    },
    sequence: {
      type: "object",
      additionalProperties: false,
      required: ["steps", "interleavedEdit"],
      properties: {
        steps: { type: "array", minItems: 3, items: { type: "object", required: ["op", "field", "number"], additionalProperties: false, properties: { op: { enum: ["resize", "move"] }, field: { type: "string" }, number: { type: "number" } } } },
        interleavedEdit: { type: "object" },
      },
    },
    mutations: {
      type: "object",
      additionalProperties: false,
      required: ["base", "resize", "move"],
      properties: {
        base: { type: "object" },
        resize: { type: "array", minItems: 8, items: mutationRow },
        move: { type: "array", minItems: 3, items: mutationRow },
      },
    },
  },
};

const POSE = { posX: ["position", 0], posY: ["position", 1], posZ: ["position", 2], angle: ["angle"] } as const;
const base = () => ({ solid: { kind: "box", width: fixture.baseWidth, depth: 0.2, height: 0.3 }, pose: { position: [0, 0, 0], axis: [0, 0, 1], angle: 0 } });

const parse = (row: { number?: number; text?: string; current?: boolean }, current: number): number => {
  if (row.current) return current;
  if (row.number !== undefined) return row.number;
  const text = (row.text ?? "").trim();
  return text === "" ? Number.NaN : Number(text);
};

const resizeOutcome = (state: ReturnType<typeof base>, field: string, value: number) => {
  const current = (state.solid as unknown as Record<string, number>)[field];
  if (current === undefined) return "refused";
  if (!Number.isFinite(value) || value <= 0) return "refused";
  return value === current ? "no-op" : "applied";
};

test("the shared stock edit fixture conforms to its schema", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
});

test("every inspector resize row has the declared outcome", () => {
  for (const row of fixture.inspector.resize) {
    const state = base();
    const value = parse(row, fixture.baseWidth);
    expect(resizeOutcome(state, "width", value), row.name).toBe(row.outcome);
  }
});

test("every inspector move row has the declared outcome", () => {
  for (const row of fixture.inspector.move) {
    const state = base();
    const path = POSE[row.field as keyof typeof POSE];
    const current = path ? (path.length === 2 ? (state.pose as any)[path[0]][path[1]] : (state.pose as any)[path[0]]) : 0;
    const value = parse(row, current);
    const actual = !path || !Number.isFinite(value) ? "refused" : value === current ? "no-op" : "applied";
    expect(actual, row.name).toBe(row.outcome);
  }
});

const edit = (state: ReturnType<typeof base>, step: { op: string; field: string; number: number }) => {
  const next = cloneDeep(state);
  if (step.op === "resize") set(next.solid, step.field, step.number);
  else set(next.pose, POSE[step.field as keyof typeof POSE].join("."), step.number);
  return next;
};

class History {
  past: ReturnType<typeof base>[] = [];
  future: ReturnType<typeof base>[] = [];
  present: ReturnType<typeof base>;
  constructor(present = base()) {
    this.present = present;
  }
  do(step: { op: string; field: string; number: number }) {
    this.past.push(this.present);
    this.present = edit(this.present, step);
    this.future = [];
  }
  undo() {
    const previous = this.past.pop();
    if (previous) {
      this.future.push(this.present);
      this.present = previous;
    }
  }
  redo() {
    const next = this.future.pop();
    if (next) {
      this.past.push(this.present);
      this.present = next;
    }
  }
}

test("the edit sequence undoes and redoes through every state and a new edit drops the redo branch", () => {
  const history = new History();
  const states = [history.present];
  for (const step of fixture.sequence.steps) {
    history.do(step);
    expect(isEqual(history.present, last(states))).toBe(false);
    states.push(history.present);
  }
  for (const expected of [...states].reverse().slice(1)) {
    history.undo();
    expect(history.present).toEqual(expected);
  }
  for (const expected of states.slice(1)) {
    history.redo();
    expect(history.present).toEqual(expected);
  }
  history.redo();
  expect(history.present as unknown).toEqual(last(states));
  history.undo();
  history.undo();
  const branchPoint = history.present;
  history.do(fixture.sequence.interleavedEdit);
  const branched = history.present;
  expect(isEqual(branched, branchPoint)).toBe(false);
  history.redo();
  expect(history.present).toEqual(branched);
  for (let index = 0; index < states.length + 3; index += 1) history.undo();
  expect(history.present).toEqual(states[0]);
});

test("every mutation row has the declared status, code and touched diff members", () => {
  const solid = fixture.mutations.base.solid as Record<string, number | string>;
  for (const row of fixture.mutations.resize) {
    const { field, size } = row.mutation;
    const current = solid[field];
    const known = typeof current === "number";
    const expected = !known ? ["rejected", "mutation.invalid-field"] : !Number.isFinite(size) || size <= 0 ? ["rejected", "mutation.invalid-value"] : size === current ? ["no-op", "mutation.no-op"] : ["applied", undefined];
    expect([row.status, row.code], row.name).toEqual(expected);
    expect(row.touches, row.name).toEqual(expected[0] === "applied" ? ["stockPayload", "stockSolid"] : []);
  }
  const pose = { position: [0, 0, 0], axis: [0, 0, 1], angle: 0 };
  for (const row of fixture.mutations.move) {
    const same = isEqual(row.mutation.newPose, pose);
    expect([row.status, row.code], row.name).toEqual(same ? ["no-op", "mutation.no-op"] : ["applied", undefined]);
    expect(row.touches, row.name).toEqual(same ? [] : ["stockPose"]);
  }
});
