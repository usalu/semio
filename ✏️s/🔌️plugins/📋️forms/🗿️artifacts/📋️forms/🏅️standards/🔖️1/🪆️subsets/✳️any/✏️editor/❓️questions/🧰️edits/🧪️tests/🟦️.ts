/** ⚖️ The TypeScript planner reproduces the shared gesture vectors; fast-json-patch derives each resulting document on its own. */
import { expect, test } from "bun:test";
import { applyPatch, type Operation } from "fast-json-patch";
import { findLastIndex, flatMap } from "lodash";
import fixture from "./🧫️fixtures/🔣️.json";
import { bulkOptions, copying, duplication, insertionPoint, movement, pasting, relocation, removal, resolveSelection, stepInsertIndex, type FormsEditEvent } from "../🟦️.ts";

const steps = fixture.steps as any[];

/** 🔧️ One event as JSON Patch operations against the document before it. */
function operations(document: any[], event: any): Operation[] {
  const step = (id: string) => document.findIndex(candidate => candidate.id === id);
  const block = (at: number, id: string) => document[at].blocks.findIndex((candidate: any) => candidate.id === id);
  switch (event.mutation) {
    case "createStep": return [{ op: "add", path: `/${event.index ?? document.length}`, value: event.step }];
    case "deleteStep": return [{ op: "remove", path: `/${step(event.id)}` }];
    case "reorderStep": {
      const rest = document.filter(candidate => candidate.id !== event.id), at = event.beforeId === null ? rest.length : rest.findIndex(candidate => candidate.id === event.beforeId);
      return [{ op: "move", from: `/${step(event.id)}`, path: `/${at}` }];
    }
    case "createBlock": return [{ op: "add", path: `/${step(event.stepId)}/blocks/${event.index}`, value: event.block }];
    case "deleteBlock": return [{ op: "remove", path: `/${step(event.stepId)}/blocks/${block(step(event.stepId), event.id)}` }];
    default: {
      const from = step(event.stepId), to = step(event.toStepId), rest = document[to].blocks.filter((candidate: any) => candidate.id !== event.blockId);
      const at = event.beforeId === null ? rest.length : rest.findIndex((candidate: any) => candidate.id === event.beforeId);
      return [{ op: "move", from: `/${from}/blocks/${block(from, event.blockId)}`, path: `/${to}/blocks/${at}` }];
    }
  }
}

function ids(): (prefix: string) => string {
  let next = 0;
  return () => `n${++next}`;
}

for (const row of fixture.cases as any[]) {
  test(row.name, () => {
    const document = row.steps ?? steps;
    const selection = resolveSelection(document, row.selected ?? []);
    const events: FormsEditEvent[] = row.op === "remove" ? removal(document, selection)
      : row.op === "duplicate" ? duplication(document, selection, ids())
      : row.op === "moveUp" || row.op === "moveDown" ? movement(document, selection, row.op === "moveUp")
      : row.op === "relocate" ? relocation(document, row.questionIds, row.toStepId, row.index)
      : pasting(document, selection, row.clipboard, ids());
    expect(events).toEqual(row.events);
    const after = events.reduce((document, event) => applyPatch(document, operations(document, event), true, false).newDocument, structuredClone(document));
    expect(Object.entries(Object.fromEntries(after.map(step => [step.id, step.blocks.map((question: any) => question.id)])))).toEqual(Object.entries(row.order));
  });
}

test("new questions and steps land behind the selection", () => {
  for (const row of fixture.insertion) {
    const selection = resolveSelection(steps, row.selected);
    expect(insertionPoint(steps, selection, row.stepId ?? undefined), row.name).toEqual(row.expected);
    expect(stepInsertIndex(steps, selection), row.name).toEqual(row.stepIndex);
  }
});

test("copying takes the selection unchanged", () => {
  expect(copying(steps, resolveSelection(steps, ["b", "d"])).questions?.map(question => question.id)).toEqual(["b", "d"]);
  expect(copying(steps, resolveSelection(steps, ["step:two"])).steps?.map(step => step.id)).toEqual(["two"]);
});

test("bulk entry keeps identities of unchanged lines", () => {
  for (const row of fixture.bulk) {
    if (row.error) expect(() => bulkOptions(fixture.options, row.text), row.name).toThrow(row.error);
    else expect(bulkOptions(fixture.options, row.text), row.name).toEqual(row.expected!);
  }
});

test("bulk placement and removal bound the number of question ID reads", () => {
  const row = fixture.placementScale;
  let idReads = 0;
  const document = Array.from({ length: row.stepCount }, (_, at) => ({
    id: "page-" + at,
    title: "Page " + at,
    blocks: Array.from({ length: row.questionsPerStep }, (_, index) => ({
      get id() { idReads++; return at + "-" + index; },
      label: "Question " + index,
      kind: "text" as const,
    })),
  }));
  const selection = resolveSelection(document, document.flatMap(step => step.blocks.map(question => question.id)));
  const selected = new Set(selection.questions);
  const target = document.find(step => step.id === row.target)!;
  const expectedQuestionIndex = findLastIndex(target.blocks, question => selected.has(question.id)) + 1;
  const expectedStepIndex = findLastIndex(document, step => step.blocks.some(question => selected.has(question.id))) + 1;
  idReads = 0;
  expect(insertionPoint(document, selection, row.target)).toEqual({ stepId: row.stepId, index: row.index });
  expect(row.index).toBe(expectedQuestionIndex);
  expect(stepInsertIndex(document, selection)).toBe(row.stepIndex);
  expect(row.stepIndex).toBe(expectedStepIndex);
  expect(idReads).toBeLessThanOrEqual(row.idReadLimit);
  const expectedRemoval = flatMap(document, step => step.blocks.map(question => ({ mutation: "deleteBlock", stepId: step.id, id: question.id })));
  idReads = 0;
  expect(removal(document, selection)).toEqual(expectedRemoval);
  expect(idReads).toBeLessThanOrEqual(row.idReadLimit);
});
