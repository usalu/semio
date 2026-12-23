/** 🧭️ Reference model of the lines of one history, written from the rule and not from the product's fold, over the same
 * corpus as the Rust law (`🦀️.rs` beside this file): an acknowledged edit is applied on the active line; a checkout makes a
 * checkpoint's state the active line, which the next edit continues when the line holds nothing later and otherwise leaves
 * for a new line; undo and redo move the cursor; reverted edits and the redo list are shared by every line. Ajv validates the
 * corpus shape and fast-json-patch folds the content. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { applyPatch } from "fast-json-patch";

//#region 🧮️Model
type Operation = { add?: number; set?: number };
type Expectation = { n: number; applied: number[]; line: number };
type Step = Operation & { do: string; checkpoint?: number; edit?: number; to?: number; refused?: boolean; expect: Expectation };
type Corpus = { comment: string; random: { seeds: number[]; steps: number }; cases: { name: string; steps: Step[] }[] };
type Edit = { operation: Operation; line: number; withdrawn: boolean };

class Model {
  private edits: Edit[] = [];
  private redo: number[] = [];
  private checkpoints: Set<number>[] = [];
  private lines: number[][] = [[]];
  private line = 0;
  private viewed: number | null = null;

  private view(viewed: number | null): number[] {
    const at = viewed ?? this.lines[this.line]!.at(-1);
    return this.edits.flatMap((edit, index) => {
      const held = at !== undefined && this.checkpoints[at]!.has(index);
      const pending = viewed === null && edit.line === this.line && !this.committed(index);
      return !edit.withdrawn && (held || pending) ? [index] : [];
    });
  }

  private committed(edit: number): boolean {
    return this.checkpoints.some((held) => held.has(edit));
  }

  private applied(): number[] {
    return this.view(this.viewed);
  }

  private commit(): void {
    const at = this.viewed ?? this.lines[this.line]!.at(-1);
    this.checkpoints.push(new Set([...(at === undefined ? [] : this.checkpoints[at]!), ...this.applied()]));
    this.lines[this.line]!.push(this.checkpoints.length - 1);
  }

  private author(operation: Operation): void {
    if (this.viewed !== null) {
      const at = this.viewed;
      this.viewed = null;
      if (this.view(at).join() !== this.view(null).join()) this.line = this.lines.push([at]) - 1;
    }
    this.edits.push({ operation, line: this.line, withdrawn: false });
    this.redo = [];
  }

  private undo(): boolean {
    const last = this.applied().at(-1);
    if (last === undefined) return false;
    this.edits[last]!.withdrawn = true;
    this.redo.push(last);
    return true;
  }

  act(step: Step): boolean {
    switch (step.do) {
      case "edit":
        this.author(step.set === undefined ? { add: step.add! } : { set: step.set });
        return true;
      case "undo":
        return this.undo();
      case "redo": {
        const edit = this.redo.pop();
        if (edit === undefined) return false;
        this.edits[edit]!.withdrawn = false;
        return true;
      }
      case "checkpoint":
        if (this.applied().every((edit) => this.committed(edit))) return false;
        this.commit();
        return true;
      case "checkout":
        if (!this.lines[this.line]!.includes(step.checkpoint!)) this.line = this.lines.findIndex((chain) => chain.includes(step.checkpoint!));
        this.viewed = step.checkpoint!;
        return true;
      case "revert":
        if (!this.applied().includes(step.edit!)) return false;
        while (this.applied().at(-1) !== step.edit) this.undo();
        return true;
      case "restore":
        if (!this.edits[step.edit!]!.withdrawn) return false;
        this.author(this.edits[step.edit!]!.operation);
        return true;
      case "alternative":
        if (this.checkpoints.length === 0) this.commit();
        this.line = this.lines.push([this.viewed ?? this.lines[this.line]!.at(-1)!]) - 1;
        this.viewed = null;
        return true;
      case "switch":
        this.line = step.to!;
        this.viewed = null;
        return true;
      case "reopen":
        return true;
      default:
        throw new Error(`unknown step ${step.do}`);
    }
  }

  shows(): Expectation {
    const applied = this.applied();
    let document = { n: 0 };
    for (const edit of applied) {
      const { add, set } = this.edits[edit]!.operation;
      document = applyPatch(document, [{ op: "replace", path: "/n", value: set ?? document.n + add! }], true, false).newDocument;
    }
    return { n: document.n, applied, line: this.line };
  }
}
//#endregion 🧮️Model

//#region 🧪️Corpus
const corpus = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8")) as Corpus;
const index = { type: "integer", minimum: 0 };
const step = {
  type: "object",
  additionalProperties: false,
  required: ["do", "expect"],
  properties: {
    do: { enum: ["edit", "undo", "redo", "checkpoint", "checkout", "revert", "restore", "alternative", "switch", "reopen"] },
    add: { type: "integer" },
    set: { type: "integer" },
    checkpoint: index,
    edit: index,
    to: index,
    refused: { type: "boolean" },
    expect: { type: "object", additionalProperties: false, required: ["n", "applied", "line"], properties: { n: { type: "integer" }, applied: { type: "array", items: index }, line: index } },
  },
};

test("the history-lines corpus has its declared shape", () => {
  const validate = new Ajv({ allErrors: true }).compile({
    type: "object",
    additionalProperties: false,
    required: ["comment", "random", "cases"],
    properties: {
      comment: { type: "string" },
      random: { type: "object", required: ["seeds", "steps"], properties: { seeds: { type: "array", items: index }, steps: index } },
      cases: { type: "array", items: { type: "object", required: ["name", "steps"], properties: { name: { type: "string" }, steps: { type: "array", items: step } } } },
    },
  });
  expect(validate(corpus) ? [] : validate.errors).toEqual([]);
});

test.each(corpus.cases.map((entry) => [entry.name, entry.steps] as const))("%s", (_, steps) => {
  const model = new Model();
  for (const [position, entry] of steps.entries()) {
    expect({ position, refused: !model.act(entry), shows: model.shows() }).toEqual({ position, refused: entry.refused ?? false, shows: entry.expect });
  }
});
//#endregion 🧪️Corpus
