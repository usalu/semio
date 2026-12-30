/** 🧰️ Selection-wide authoring edits, the twin of the Rust planner: each gesture yields one batch of neighbour-addressed events. */
import type { FormExpr, FormQuestion, FormQuestionOption, FormStep } from "../../../🧬️schema/🧱️form-model/🟦️.ts";
import { renamePlaceholders } from "../../../🧬️schema/📨️response/📊️report/🪈️piping/🟦️.ts";

export const MAXIMUM_BULK_OPTIONS = 200;
export type FormsSelection = { readonly step: string | null; readonly questions: readonly string[] };
export type FormsClipboard = { readonly steps?: readonly FormStep[]; readonly questions?: readonly FormQuestion[] };
export type FormsEditEvent = { readonly mutation: string } & Record<string, unknown>;
type NextId = (prefix: string) => string;

/** 🎯️ The framework selection in document order. A selected step covers its questions; stale ids are dropped. */
export function resolveSelection(steps: readonly FormStep[], ids: readonly string[]): FormsSelection {
  const selected = new Set(ids), step = steps.find(candidate => selected.has(`step:${candidate.id}`));
  return step ? { step: step.id, questions: [] } : { step: null, questions: steps.flatMap(candidate => candidate.blocks).filter(question => selected.has(question.id)).map(question => question.id) };
}

/** 📍️ Where a new question lands: after the selection, otherwise at the end of the given or last step. */
export function insertionPoint(steps: readonly FormStep[], selection: FormsSelection, stepId?: string): { stepId: string | null; index: number | null } {
  const ranks = new Map<string, number>();
  for (const [rank, id] of selection.questions.entries()) ranks.set(id, rank);
  let bestRank = -1;
  let bestStep: string | undefined;
  let bestIndex: number | null = null;
  if (ranks.size) {
    for (const step of steps) {
      if (stepId !== undefined && stepId !== step.id) continue;
      for (const [index, question] of step.blocks.entries()) {
        const rank = ranks.get(question.id);
        if (rank === undefined) continue;
        if (rank + 1 === selection.questions.length) return { stepId: step.id, index: index + 1 };
        if (rank > bestRank) {
          bestRank = rank;
          bestStep = step.id;
          bestIndex = index + 1;
        }
      }
    }
  }
  return { stepId: bestStep ?? stepId ?? selection.step ?? steps.at(-1)?.id ?? null, index: bestIndex };
}

/** 📍️ Where a new step lands: after the selected step or the step of the selection, otherwise at the end. */
export function stepInsertIndex(steps: readonly FormStep[], selection: FormsSelection): number | null {
  if (selection.step !== null) {
    const at = steps.findIndex(step => step.id === selection.step);
    if (at >= 0) return at + 1;
  }
  const selected = new Set(selection.questions);
  if (!selected.size) return null;
  const at = steps.findLastIndex(step => step.blocks.some(question => selected.has(question.id)));
  return at < 0 ? null : at + 1;
}

/** 🗑️ Removes the selected step with its questions, or every selected question. */
export function removal(steps: readonly FormStep[], selection: FormsSelection): FormsEditEvent[] {
  if (selection.step !== null) return [{ mutation: "deleteStep", id: selection.step }];
  const remaining = new Set(selection.questions);
  if (!remaining.size) return [];
  const owners = new Map<string, string>();
  pages: for (const step of steps) {
    for (const question of step.blocks) {
      const id = question.id;
      if (remaining.delete(id)) {
        owners.set(id, step.id);
        if (!remaining.size) break pages;
      }
    }
  }
  return selection.questions.flatMap(id => {
    const stepId = owners.get(id);
    return stepId === undefined ? [] : [{ mutation: "deleteBlock", stepId, id }];
  });
}

function remap(expression: FormExpr, names: ReadonlyMap<string, string>): FormExpr {
  const node = expression as Record<string, any>;
  if (node.kind === "var") return { ...node, name: names.get(node.name) ?? node.name } as FormExpr;
  const next: Record<string, unknown> = { ...node };
  for (const key of ["left", "right", "expr"]) if (node[key] !== undefined) next[key] = remap(node[key], names);
  if (node.items !== undefined) next.items = node.items.map((item: FormExpr) => remap(item, names));
  return next as FormExpr;
}

function freshQuestions(questions: readonly FormQuestion[], names: Map<string, string>, nextId: NextId): FormQuestion[] {
  return questions.map(question => {
    const id = nextId("q");
    names.set(question.id, id);
    return { ...structuredClone(question), id };
  });
}

function freshStep(step: FormStep, names: Map<string, string>, nextId: NextId): FormStep {
  const id = nextId("step");
  return { ...step, id, blocks: freshQuestions(step.blocks, names, nextId) };
}

function remapQuestion(question: FormQuestion, names: ReadonlyMap<string, string>): FormQuestion {
  return {
    ...question,
    label: renamePlaceholders(question.label, names),
    ...(question.description !== undefined ? { description: renamePlaceholders(question.description, names) } : {}),
    ...(question.text !== undefined ? { text: renamePlaceholders(question.text, names) } : {}),
    ...(question.condition ? { condition: remap(question.condition, names) } : {}),
    ...(question.expression ? { expression: remap(question.expression, names) } : {}),
  };
}

function remapStep(step: FormStep, names: ReadonlyMap<string, string>): FormStep {
  return {
    ...step,
    title: renamePlaceholders(step.title, names),
    ...(step.description !== undefined ? { description: renamePlaceholders(step.description, names) } : {}),
    ...(step.condition ? { condition: remap(step.condition, names) } : {}),
    blocks: step.blocks.map(question => remapQuestion(question, names)),
  };
}

const createQuestions = (stepId: string, index: number, blocks: readonly FormQuestion[]): FormsEditEvent[] => blocks.map((block, offset) => ({ mutation: "createBlock", stepId, block, index: index + offset }));

/** 🪞️ Inserts copies behind the selected step, or behind the last selected question of each step. */
export function duplication(steps: readonly FormStep[], selection: FormsSelection, nextId: NextId): FormsEditEvent[] {
  const names = new Map<string, string>();
  if (selection.step !== null) {
    const at = steps.findIndex(step => step.id === selection.step);
    return at < 0 ? [] : [{ mutation: "createStep", step: remapStep(freshStep(steps[at]!, names, nextId), names), index: at + 1 }];
  }
  const selected = new Set(selection.questions);
  const groups = steps.flatMap(step => {
    const last = step.blocks.reduce((found, question, index) => (selected.has(question.id) ? index : found), -1);
    if (last < 0) return [];
    const copies = freshQuestions(step.blocks.filter(question => selected.has(question.id)), names, nextId);
    return [{ stepId: step.id, index: last + 1, copies }];
  });
  return groups.flatMap(({ stepId, index, copies }) => createQuestions(stepId, index, copies.map(question => remapQuestion(question, names))));
}

type Outline = { id: string; questions: string[] }[];
const outlineOf = (steps: readonly FormStep[]): Outline => steps.map(step => ({ id: step.id, questions: step.blocks.map(question => question.id) }));
const find = (outline: Outline, id: string): [number, number] | undefined => {
  for (const [at, step] of outline.entries()) { const index = step.questions.indexOf(id); if (index >= 0) return [at, index]; }
  return undefined;
};

/** 📦️ Records one move unless it would leave the question where it already is. */
function place(outline: Outline, events: FormsEditEvent[], id: string, to: number, before: string | null): void {
  const found = find(outline, id);
  if (!found) return;
  const [at, index] = found;
  if (at === to && (outline[at]!.questions[index + 1] ?? null) === before) return;
  outline[at]!.questions.splice(index, 1);
  const position = before === null ? -1 : outline[to]!.questions.indexOf(before);
  outline[to]!.questions.splice(position < 0 ? outline[to]!.questions.length : position, 0, id);
  events.push({ mutation: "moveBlockToStep", stepId: outline[at]!.id, blockId: id, toStepId: outline[to]!.id, beforeId: before });
}

/** ↕️ Moves the selected step or questions one position; questions cross into the neighbouring step at the ends. */
export function movement(steps: readonly FormStep[], selection: FormsSelection, up: boolean): FormsEditEvent[] {
  if (selection.step !== null) {
    const at = steps.findIndex(step => step.id === selection.step);
    if (at < 0 || (up ? at === 0 : at + 1 === steps.length)) return [];
    return [{ mutation: "reorderStep", id: selection.step, beforeId: up ? steps[at - 1]!.id : steps[at + 2]?.id ?? null }];
  }
  const selected = new Set(selection.questions), outline = outlineOf(steps), events: FormsEditEvent[] = [];
  for (const id of up ? selection.questions : [...selection.questions].reverse()) {
    const found = find(outline, id);
    if (!found) continue;
    const [at, index] = found, blocks = outline[at]!.questions;
    if (up) {
      if (index > 0) { if (!selected.has(blocks[index - 1]!)) place(outline, events, id, at, blocks[index - 1]!); }
      else if (at > 0) place(outline, events, id, at - 1, null);
    } else if (index + 1 < blocks.length) {
      if (!selected.has(blocks[index + 1]!)) place(outline, events, id, at, blocks[index + 2] ?? null);
    } else if (at + 1 < outline.length) place(outline, events, id, at + 1, outline[at + 1]!.questions[0] ?? null);
  }
  return events;
}

/** 🚚️ Lands the questions contiguously at `index` of the step, counted without them. */
export function relocation(steps: readonly FormStep[], questionIds: readonly string[], toStepId: string, index: number): FormsEditEvent[] {
  const outline = outlineOf(steps), to = outline.findIndex(step => step.id === toStepId);
  if (to < 0) throw new Error("forms.question.missing-step");
  if (!questionIds.length || questionIds.some(id => !find(outline, id))) throw new Error("forms.question.missing");
  const moving = new Set(questionIds), before = outline[to]!.questions.filter(id => !moving.has(id))[index] ?? null, events: FormsEditEvent[] = [];
  for (const id of questionIds) place(outline, events, id, to, before);
  return events;
}

/** 📋️ The selected step or questions, unchanged. */
export function copying(steps: readonly FormStep[], selection: FormsSelection): FormsClipboard {
  const selected = new Set(selection.questions), copied = steps.filter(step => step.id === selection.step), questions = steps.flatMap(step => step.blocks).filter(question => selected.has(question.id));
  return { ...(copied.length ? { steps: structuredClone(copied) } : {}), ...(questions.length ? { questions: structuredClone(questions) } : {}) };
}

/** 📥️ Inserts clipboard content after the selection under new identities. */
export function pasting(steps: readonly FormStep[], selection: FormsSelection, clipboard: FormsClipboard, nextId: NextId): FormsEditEvent[] {
  const names = new Map<string, string>(), start = stepInsertIndex(steps, selection);
  const pages = (clipboard.steps ?? []).map(step => freshStep(step, names, nextId));
  const questions = freshQuestions(clipboard.questions ?? [], names, nextId);
  const events: FormsEditEvent[] = pages.map((step, offset) => ({ mutation: "createStep", step: remapStep(step, names), index: start === null ? null : start + offset }));
  if (!questions.length) return events;
  const copies = questions.map(question => remapQuestion(question, names));
  const point = insertionPoint(steps, selection), step = steps.find(candidate => candidate.id === point.stepId);
  if (step) events.push(...createQuestions(step.id, point.index ?? step.blocks.length, copies));
  else events.push({ mutation: "createStep", step: { id: nextId("step"), title: "", blocks: copies }, index: null });
  return events;
}

/** 🔤️ One choice per non-empty line. A line naming an existing label keeps that choice's value and image; a repeated line that names no further choice is skipped. */
export function bulkOptions(existing: readonly FormQuestionOption[], text: string): FormQuestionOption[] {
  const lines = text.split(/\r?\n/u).map(line => line.trim()).filter(Boolean);
  if (!lines.length) throw new Error("forms.options.empty");
  const remaining: (FormQuestionOption | undefined)[] = [...existing], seen = new Set<string>();
  const kept = lines.flatMap(line => {
    const at = remaining.findIndex(option => option?.label === line), option = remaining[at], first = !seen.has(line);
    if (at >= 0) remaining[at] = undefined;
    seen.add(line);
    return first || option ? [{ option, line }] : [];
  });
  if (kept.length > MAXIMUM_BULK_OPTIONS) throw new Error("forms.options.too-many");
  const taken = new Set([...existing, ...kept.map(entry => entry.option)].flatMap(option => (option ? [option.value] : [])));
  let number = 0;
  return kept.map(({ option, line }) => {
    if (option) return { ...option };
    let value: string;
    do value = `option${++number}`; while (taken.has(value));
    taken.add(value);
    return { value, label: line };
  });
}
