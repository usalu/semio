import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as checkpoint from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/💾️draft-checkpoint/🟦️.ts";
import { inputCommitReceiptMatchesPublicationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";

const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx", "utf8");
const begin = source.indexOf("type DraftPending =");
const end = source.indexOf("function inputDraftScope(", begin);
assert.ok(begin >= 0 && end > begin);
let extracted = source.slice(begin, end);
const candidate = process.argv.includes("--candidate");
function replaceOnce(from: string, to: string) {
  assert.equal(extracted.split(from).length, 2, "source anchor drift: " + from);
  extracted = extracted.replace(from, to);
}
if (candidate) {
  replaceOnce("type DraftPending = { value: string; raw: string;", "type DraftPending = { basePublished: string; value: string; raw: string;");
  replaceOnce("type DraftState = { scope: string;", "type DraftState = { checkpointRebase: { base: string; published: string; revision: string; raw: string } | null; scope: string;");
  replaceOnce("() => ({ scope, lifetime: owner,", "() => ({ checkpointRebase: null, scope, lifetime: owner,");
  replaceOnce("const pending: DraftPending = { value: next.publication,", "const pending: DraftPending = { basePublished: state.published, value: next.publication,");
  replaceOnce("if (matches) {\n      state.awaiting = null;", `if (matches) {
      if (!pending.cancelled && pending.baseRevision !== null && pending.outcome?.kind === "applied" && pending.outcome.commit && state.revision !== null && state.published === pending.value) {
        state.checkpointRebase = { base: state.checkpointRebase?.published === pending.basePublished && state.checkpointRebase.revision === pending.baseRevision ? state.checkpointRebase.base : pending.basePublished, published: state.published, revision: state.revision, raw: pending.raw };
      }
      state.awaiting = null;`);
  replaceOnce("  useEffect(() => {\n    if (!checkpointKey || !checkpointStorage) return;\n    const checkpoint = readCheckpointV1(checkpointStorage, checkpointKey);", `  useEffect(() => {
    const rebase = state.checkpointRebase;
    if (!rebase) return;
    if (!checkpointKey || !checkpointStorage || state.conflicted) { state.checkpointRebase = null; return; }
    if (state.revision !== rebase.revision || state.published !== rebase.published) {
      const successor = state.awaiting;
      if (!successor || successor.cancelled || successor.baseRevision !== rebase.revision || successor.basePublished !== rebase.published) state.checkpointRebase = null;
      return;
    }
    state.checkpointRebase = null;
    const saved = readCheckpointV1(checkpointStorage, checkpointKey);
    if (saved && saved.base === rebase.base && saved.draft === state.draft && saved.draft !== rebase.raw) writeCheckpointV1(checkpointStorage, checkpointKey, { base: rebase.published, draft: saved.draft });
  });
  useEffect(() => {
    if (!checkpointKey || !checkpointStorage) return;
    const checkpoint = readCheckpointV1(checkpointStorage, checkpointKey);`);
  replaceOnce("pending.settled = true;\n        acknowledge();", "pending.settled = true;\n        if (acknowledge()) update();");
  replaceOnce("}, () => { if (checkpointKey && checkpointStorage) writeCheckpointV1", "}, () => { state.checkpointRebase = null; if (checkpointKey && checkpointStorage) writeCheckpointV1");
}
if (process.argv.includes("--revisit")) {
  assert.ok(candidate);
  replaceOnce("type DraftPending = { basePublished: string;", "type DraftPending = { editGeneration: number; basePublished: string;");
  replaceOnce("type DraftState = { checkpointRebase:", "type DraftState = { editGeneration: number; checkpointRebase:");
  replaceOnce("() => ({ checkpointRebase: null,", "() => ({ editGeneration: 0, checkpointRebase: null,");
  replaceOnce("const pending: DraftPending = { basePublished: state.published,", "const pending: DraftPending = { editGeneration: state.editGeneration, basePublished: state.published,");
  replaceOnce("    const accepted = acknowledge();", "    const editedAfterPending = state.awaiting !== null && !state.awaiting.cancelled && state.editGeneration !== state.awaiting.editGeneration;\n    const accepted = acknowledge();");
  replaceOnce("if (state.draft === previous && state.queue.length === 0)", "if (state.draft === previous && state.queue.length === 0 && !editedAfterPending)");
  replaceOnce("(next) => { state.draft = next;", "(next) => { state.editGeneration += 1; state.draft = next;");
  replaceOnce("next === state.published ? null : { base: checkpoint && checkpoint.draft !== state.published ? checkpoint.base : state.published, draft: next }", "next === state.published && !state.awaiting && state.queue.length === 0 ? null : { base: checkpoint && (checkpoint.hold || checkpoint.draft !== state.published) ? checkpoint.base : state.published, draft: next, hold: Boolean(state.awaiting || state.queue.length) }");
  replaceOnce("{ base: rebase.published, draft: saved.draft }", "{ base: rebase.published, draft: saved.draft, hold: Boolean(state.awaiting || state.queue.length) }");
  replaceOnce("{ base: state.published, draft: state.draft }", "{ base: state.published, draft: state.draft, hold: Boolean(state.awaiting || state.queue.length) }");
  replaceOnce("if (saved && saved.base === rebase.base && saved.draft === state.draft && saved.draft !== rebase.raw) writeCheckpointV1(checkpointStorage, checkpointKey, { base: rebase.published, draft: saved.draft, hold: Boolean(state.awaiting || state.queue.length) });", "if (saved && saved.base === rebase.base && saved.draft === state.draft) { if (saved.draft === rebase.raw && saved.draft === rebase.published) writeCheckpointV1(checkpointStorage, checkpointKey, null); else if (saved.draft !== rebase.raw) writeCheckpointV1(checkpointStorage, checkpointKey, { base: rebase.published, draft: saved.draft, hold: Boolean(state.awaiting || state.queue.length) }); }");
}
if (process.argv.includes("--trace")) {
  replaceOnce("if (matches) {\n", "globalThis.__draftTrace('ack', { matches, published: state.published, revision: state.revision, base: pending.basePublished, raw: pending.raw, receipt: pending.outcome?.commit?.revision, prior: state.checkpointRebase });\n    if (matches) {\n");
  replaceOnce("state.checkpointRebase = { base:", "state.checkpointRebase = { base:");
  replaceOnce("const rebase = state.checkpointRebase;\n", "const rebase = state.checkpointRebase;\n    globalThis.__draftTrace('effect', { rebase, published: state.published, revision: state.revision, conflicted: state.conflicted, draft: state.draft, saved: checkpointKey && checkpointStorage ? readCheckpointV1(checkpointStorage, checkpointKey) : null });\n");
  replaceOnce("const pending: DraftPending = { basePublished: state.published,", "globalThis.__draftTrace('send', { value: next.value, published: state.published, revision: state.revision, rebase: state.checkpointRebase });\n        const pending: DraftPending = { basePublished: state.published,");
}
const code = new Bun.Transpiler({ loader: "ts" }).transformSync(extracted);
const receipt = (revision: string) => ({ kind: "applied", inputSeq: 1, commit: { revision } });

async function run(order: "publication-first" | "receipt-first", kind: "own" | "queued" | "foreign" | "foreign-same" | "discard") {
  const values = new Map<string, string>();
  const storage = {
    get length() { return values.size; }, key: (i: number) => [...values.keys()][i] ?? null,
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => { values.set(key, value); },
    removeItem: (key: string) => { values.delete(key); },
  } as Storage;
  const slots: any[] = [];
  let index = 0, pendingEffects: (() => void)[] = [], dirty = false;
  function useState(initial: unknown) {
    const n = index++;
    if (!slots[n]) slots[n] = { value: initial };
    return [slots[n].value, (next: any) => { slots[n].value = typeof next === "function" ? next(slots[n].value) : next; dirty = true; }];
  }
  function useRef(initial: unknown) {
    const n = index++;
    return slots[n] ??= { current: initial };
  }
  function useEffect(effect: () => (() => void) | void, deps?: unknown[]) {
    const n = index++;
    const prior = slots[n];
    const changed = !prior || !deps || !prior.deps || deps.length !== prior.deps.length || deps.some((v, i) => v !== prior.deps[i]);
    if (changed) {
      slots[n] = { deps };
      pendingEffects.push(() => { prior?.cleanup?.(); slots[n].cleanup = effect(); });
    }
  }
  const names = ["useState", "useRef", "useEffect", "browserDraftStorageV1", "checkpointOutcomeV1",
    "discardPublishedCheckpointV1", "readCheckpointV1", "writeCheckpointV1",
    "inputCommitReceiptMatchesPublicationV1", "INPUT_COMMIT_CAPACITY_V1"];
  const hook = new Function(...names, code + "\nreturn useCommitDraft;")(
    useState, useRef, useEffect, () => storage, checkpoint.checkpointOutcomeV1,
    checkpoint.discardPublishedCheckpointV1, checkpoint.readCheckpointV1, checkpoint.writeCheckpointV1,
    inputCommitReceiptMatchesPublicationV1, 32);
  let published = "A", revision = "1", output: any, resolve!: (v: any) => void, sends = 0;
  const owner = {};
  const send = () => { sends++; return new Promise(r => { resolve = r; }); };
  function render() {
    dirty = false; index = 0; pendingEffects = [];
    output = hook(published, "scope", "guard", revision, send, (x: string) => x, owner, "key");
    for (const effect of pendingEffects) effect();
  }
  async function flush() {
    for (let n = 0; n < 8; n++) { await Promise.resolve(); if (dirty) render(); }
  }
  render();
  output[1]("B"); render();
  output[2]("B"); render();
  assert.equal(sends, 1);
  output[1]("C"); render();
  assert.deepEqual(checkpoint.readCheckpointV1(storage, "key"), {base:"A", draft:"C"});
  if (kind === "queued") { output[2]("C"); render(); assert.equal(sends, 1); }
  if (kind === "discard") { output[3](); render(); assert.equal(checkpoint.readCheckpointV1(storage, "key"), null); }
  const publish = () => { published = kind === "foreign" ? "X" : "B"; revision = kind === "foreign" || kind === "foreign-same" ? "3" : "2"; render(); };
  if (order === "publication-first") { publish(); resolve(receipt("2")); }
  else { resolve(receipt("2")); await flush(); publish(); }
  await flush();
  if (kind === "discard") {
    assert.equal(checkpoint.readCheckpointV1(storage, "key"), null);
    return;
  }
  assert.deepEqual(checkpoint.readCheckpointV1(storage, "key"), {base: candidate && (kind === "own" || kind === "queued") ? "B" : "A", draft:"C"}, order + "/" + kind);
  assert.equal(checkpoint.checkpointOutcomeV1(checkpoint.readCheckpointV1(storage, "key")!, published), candidate && (kind === "own" || kind === "queued") ? "restore" : "conflict");
  assert.equal(output[4], kind === "foreign" || kind === "foreign-same");
  if (kind === "queued") assert.equal(sends, 2);
}

for (const order of ["publication-first", "receipt-first"] as const)
  for (const kind of ["own", "queued", "foreign", "foreign-same", "discard"] as const) await run(order, kind);
console.log((candidate ? "in-memory candidate" : "actual extracted hook") + ": ten acknowledgement/publication/queue/discard controls passed");
