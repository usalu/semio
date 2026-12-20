/** ⚖️ The tree facts required before and after the two-peer concurrent edit. */
export type Step = Readonly<{ index: number; id: string; kind: string }>;
import { processTreeRowKeyV1 } from "./🟦️.ts";

export type Edge = Readonly<{ id: string; parent: string | null }>;
/** 🌳️ Reads canonical parentage from the DOM's depth-first row order and accessible levels. */
export function processTreeEdgesV1(rows: readonly { readonly domId: string; readonly level: number }[]): Edge[] {
  const ancestors: { id: string; level: number }[] = [];
  return rows.map(({ domId, level }) => {
    const id = processTreeRowKeyV1(domId);
    if (!id || !Number.isInteger(level) || level < 1) throw Error("A tree row has no valid identity or level");
    while (ancestors.length && ancestors.at(-1)!.level >= level) ancestors.pop();
    const parent = ancestors.at(-1)?.id ?? null;
    ancestors.push({ id, level });
    return { id, parent };
  });
}
export type Projection = Readonly<{ a: readonly Step[]; b: readonly Step[]; treeA: readonly Edge[]; treeB: readonly Edge[] }>;
const equal = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
const valid = (steps: readonly Step[]): boolean => steps.every((step, index) => step.index === index && /^step-[a-z0-9-]+$/u.test(step.id) && step.kind === "Cut") && new Set(steps.map(step => step.id)).size === steps.length;
const unique = (tree: readonly Edge[]): boolean => new Set(tree.map(edge => edge.id)).size === tree.length;

/** 🌳️ One cut is shared and each of its two outputs exists under it on both peers. */
export function splitBaselineV1(read: Projection): boolean {
  if (!valid(read.a) || read.a.length !== 1 || !equal(read.a, read.b) || !equal(read.treeA, read.treeB) || !unique(read.treeA)) return false;
  const seed = read.a[0]!.id;
  return read.treeA.filter(edge => edge.parent === null).length === 1 && read.treeA.some(edge => edge.id === seed && edge.parent !== null)
    && [0, 1].every(index => read.treeA.some(edge => edge.id === `${seed}#${index}` && edge.parent === seed));
}

/** 🤝️ Exactly two new steps converge, each under a different output of the baseline cut. */
export function branchConvergenceV1(before: readonly Step[], pieces: readonly string[], read: Projection): boolean {
  if (!valid(before) || before.length !== 1 || !equal(pieces, [`${before[0]!.id}#0`, `${before[0]!.id}#1`]) || !valid(read.a) || !equal(read.a, read.b) || read.a.length !== 3 || !before.every(old => read.a.some(step => step.id === old.id))) return false;
  const added = read.a.filter(step => !before.some(old => old.id === step.id)).map(step => step.id);
  if (added.length !== 2 || !unique(read.treeA) || !unique(read.treeB)) return false;
  const parents = (tree: readonly Edge[]) => tree.filter(edge => added.includes(edge.id)).map(edge => edge.parent).sort();
  return equal(parents(read.treeA), pieces) && equal(parents(read.treeB), pieces);
}

/** 🔌️ After catch-up, returns the first real output of the one shared offline cut. */
export function reconnectInputV1(read: Projection): string | null {
  if (!splitBaselineV1(read)) return null;
  return `${read.a[0]!.id}#0`;
}

/** ↩️ Requires the baseline and the exact authored steps at every undo/reload checkpoint. */
export function editCheckpointsV1(stages: readonly (readonly Step[])[]): boolean {
  if (stages.length !== 7 || stages.some(steps => !valid(steps))) return false;
  const ids = stages.map(steps => steps.map(step => step.id));
  const [initial, afterA, afterB, undoA, undoB, redoB, reload] = ids;
  if (initial!.length !== 1 || afterA!.length !== 2 || afterB!.length !== 3 || undoA!.length !== 2) return false;
  const seed = initial![0]!, a = afterA!.find(id => id !== seed), b = afterB!.find(id => !afterA!.includes(id));
  const same = (actual: readonly string[], expected: readonly string[]) => actual.length === expected.length && expected.every(id => actual.includes(id));
  return !!a && !!b && same(afterA!, [seed, a]) && same(afterB!, [seed, a, b]) && same(undoA!, [seed, b])
    && same(undoB!, [seed]) && same(redoB!, [seed, b]) && equal(reload, redoB);
}

/** ↩️ Both peers retain exactly the requested authors under their original split outputs. */
export function crossUndoStateV1(seed: string, a: string, b: string, present: readonly string[], read: Projection): boolean {
  if (new Set([seed, a, b]).size !== 3 || !present.every(id => id === a || id === b) || new Set(present).size !== present.length || !valid(read.a) || !equal(read.a, read.b) || read.a.length !== present.length + 1) return false;
  if (![seed, ...present].every(id => read.a.some(step => step.id === id))) return false;
  return [read.treeA, read.treeB].every(tree => unique(tree) && tree.some(edge => edge.id === seed && edge.parent !== null)
    && [0, 1].every(index => tree.some(edge => edge.id === `${seed}#${index}` && edge.parent === seed))
    && present.every(id => tree.some(edge => edge.id === id && edge.parent === `${seed}#${id === a ? 0 : 1}`)));
}
