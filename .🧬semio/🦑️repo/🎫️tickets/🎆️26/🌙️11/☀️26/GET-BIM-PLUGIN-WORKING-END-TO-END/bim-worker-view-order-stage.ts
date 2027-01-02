import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const combinedPin = "034c02bfc5e7f458d05ca3e0e7a8c598c603bd320d0de32dcb945b1a0cd3a087";
const worker = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker";
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

const edits = [
  {
    path: worker + "/🟦️.ts",
    before: "91017d057e6f206707102087d0b170b7ffdb4ad371c062d6298a65bc6205ad59",
    old: `      if (state?.openClientInstanceId === context.clientInstanceId && JSON.stringify(state.browserActorViewState) !== JSON.stringify(context.viewState)) {
        state.browserActorViewState = context.viewState;
        state.browserActorReservation?.refreshHostView();
      }`,
    next: `      if (!state || state.closed || state.docAbort.signal.aborted || state.openClientInstanceId !== context.clientInstanceId) break;
      const previousRevision = state.browserActorViewRevision;
      if (previousRevision !== null && BigInt(context.viewRevision) <= BigInt(previousRevision)) break;
      state.browserActorViewRevision = context.viewRevision;
      state.browserActorViewState = context.viewState;
      state.browserActorReservation?.refreshHostView();`,
  },
  {
    path: worker + "/🧾️document-state/🟦️.ts",
    before: "7759804168c5ebe20d272b4cd6eeeeda4b0dddf2e6ccfc95b0dfa5144d82226b",
    old: "  browserActorViewState: ResolvedPluginViewState | null;",
    next: "  browserActorViewState: ResolvedPluginViewState | null;\n  browserActorViewRevision: string | null;",
  },
  {
    path: worker + "/♻️artifact-lifecycle/🟦️.ts",
    before: "13586fb63e157c141ea29d0c8a1a88a660b3d875260174a430ec768918837993",
    old: "    browserActorViewState: null,",
    next: "    browserActorViewState: null,\n    browserActorViewRevision: null,",
  },
  {
    path: worker + "/🛑️session-teardown/🟦️.ts",
    before: "1f49a2e219fa54fa838332ebbca826e4e31382871200bb43a378fb13d15fe687",
    old: "  state.browserActorViewState = null;",
    next: "  state.browserActorViewState = null;\n  state.browserActorViewRevision = null;",
  },
] as const;

async function pinned(path: string, pin: string) {
  assert.ok((await lstat(path)).isFile(), "Expected an exact physical input " + path);
  const bytes = await readFile(path);
  assert.equal(sha(bytes), pin, path);
  return bytes.toString("utf8");
}

const prior = [
  [generated, "bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json", "8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73"],
  [generated, "bim-dxf-mounted-cancel-merged.json", "5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],
  [import.meta.dirname, "bim-dxf-history-limit-layer-review.json", "4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],
  [import.meta.dirname, "bim-ifc-header-preview-shared-layer-review.json", "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],
  [generated, "bim-schedule-successor-034c02bfc5e7f458d05c.json", combinedPin],
  [import.meta.dirname, "bim-tooling-projection-layer-review.json", "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b"],
] as const;

async function ancestryPathsV1() {
  const ancestors = await Promise.all(prior.map(async ([folder, name, pin]) => JSON.parse(await pinned(join(folder, name), pin))));
  return new Set<string>(ancestors.flatMap(review => review.changes.map((row: { path: string }) => row.path)));
}

/** 🪟 Prepares Worker retention of an owner-issued view revision without selecting it. */
export async function prepareWorkerViewOrderV1() {
  const snapshot = JSON.parse(await pinned(join(generated, "bim-candidate-source-1625.json"), sourcePin));
  assert.ok(typeof snapshot.root === "string" && isAbsolute(snapshot.root), "Expected frozen source root");
  const occupied = await ancestryPathsV1();
  const files = await Promise.all(edits.map(async ({ path, before, old, next }) => {
    assert.ok(!occupied.has(path), "Ordered Worker view overlaps a reviewed path " + path);
    const input = join(snapshot.root, path);
    assert.ok(Buffer.byteLength(input) <= 256, "Frozen path exceeds its byte limit " + path);
    const text = await pinned(input, before);
    assert.equal(text.split(old).length, 2, "Ordered Worker source anchor changed " + path);
    const source = text.replace(old, next);
    return { path, before, after: sha(source), source };
  }));
  const review = {
    schema: "semio.bim.source-layer-review/v1",
    changes: files.map(({ path, before, after }) => ({ path, before, after, stage: "host", source: "object" })),
  };
  return { review, files };
}

/** 📬 Combines the exact wire and Worker patches without selecting an incompatible producer. */
export async function prepareWorkerOrderedTransportV1() {
  const wireFolder = join(generated, "bim-view-revision-stage");
  const wirePin = "cc726787fa6476a552e13a10abb3c38e8b41ce591775e61c850a82f288b57407";
  type Row = { path: string; before: string; after: string; stage: string; source: string };
  const wire = JSON.parse(await pinned(join(wireFolder, "review.json"), wirePin)) as { schema: string; changes: Row[] };
  assert.equal(wire.schema, "semio.bim.source-layer-review/v1");
  assert.equal(wire.changes.length, 4);
  const worker = await prepareWorkerViewOrderV1();
  const snapshot = JSON.parse(await pinned(join(generated, "bim-candidate-source-1625.json"), sourcePin));
  const occupied = await ancestryPathsV1();
  for (const row of worker.review.changes) occupied.add(row.path);
  const files = await Promise.all(wire.changes.map(async row => {
    assert.ok(!occupied.has(row.path) && row.source === "object" && row.stage === "host", "Ordered wire overlaps a reviewed path " + row.path);
    const input = join(snapshot.root, row.path);
    assert.ok(Buffer.byteLength(input) <= 256, "Frozen path exceeds its byte limit " + row.path);
    await pinned(input, row.before);
    return { path: row.path, before: row.before, after: row.after, source: await pinned(join(wireFolder, row.after), row.after) };
  }));
  const changes = [...wire.changes, ...worker.review.changes];
  assert.equal(new Set(changes.map(row => row.path)).size, 8);
  return { review: { schema: wire.schema, changes }, files: [...files, ...worker.files], root: snapshot.root as string };
}

async function publish(path: string, bytes: string) {
  const work = await mkdtemp(join(dirname(path), "wr-"));
  try {
    const file = join(work, "x");
    await writeFile(file, bytes, { flag: "wx" });
    try { await link(file, path); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      await pinned(path, sha(bytes));
    }
  } finally { await rm(work, { recursive: true, force: true }); }
}

if (import.meta.main) {
  const { review, files } = await prepareWorkerOrderedTransportV1();
  for (const { after, source } of files) await publish(join(generated, "sheet-objects", after), source);
  const bytes = JSON.stringify(review) + "\n";
  const pin = sha(bytes);
  const path = join(generated, "bim-worker-ordered-transport-review-" + pin.slice(0, 20) + ".json");
  await publish(path, bytes);
  console.log(JSON.stringify({ path, pin, parent: combinedPin, paths: files.length, selected: false }));
}
