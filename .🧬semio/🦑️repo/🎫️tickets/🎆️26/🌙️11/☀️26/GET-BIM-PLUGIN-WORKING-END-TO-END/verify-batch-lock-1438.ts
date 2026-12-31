import { bimLockReportNameV1, describeBimLockReviewV1 } from "./bim-lock-review.ts";
import { readBimNativeLockCustodyV1 } from "./bim-lock-native-custody.ts";
import deferredRenderer from "./bim-deferred-renderer.json" with { type: "json" };
import { existsSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { randomUUID } from "node:crypto";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { landBaseProblemsV1, landChangesetV1, landClosureIdentityV1, landStageReceiptV1, readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { landClosedLockV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts";
import { landClosureSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/📌️sources/🟦️.ts";
import { landLiveBytesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";

const [input, output, planPin, ...options] = process.argv.slice(2);
const frozen = options[0] === "--frozen-base" ? options.splice(0, 3) : undefined;
const mode = options[0] === "landed" || options[0] === "snapshot-selection" ? options.shift() : undefined;
const reviewed = options[0] === "--reviewed" && /^[a-f0-9]{64}$/u.test(options[1] ?? "") && options.length === 2 ? options[1] : undefined;
if ((options.length > 0 && !reviewed) || (output === "sources" && (mode || reviewed)) || (frozen && (mode || frozen.length !== 3 || !/^[a-f0-9]{64}$/u.test(frozen[2]!)))) {
  throw new Error("Unrecognized source verification mode or lock review pin");
}
if (![input, output].every(value => /^[a-z0-9][a-z0-9-]{0,15}$/u.test(value ?? "")) || !/^[a-f0-9]{64}$/u.test(planPin ?? "")) throw new Error("Provide source stage, lock stage and audited plan hash");
const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
async function verify(workspace: string, frozenDigest?: string, frozenClosure?: string, signal?: AbortSignal) {
  const planBytes = readFileSync(join(root, "overlay-batch-plan.json"));
  if (Bun.SHA256.hash(planBytes, "hex") !== planPin) throw new Error("Audit plan changed");
  const plan = JSON.parse(planBytes.toString("utf8"));
  for (const [path, expected] of Object.entries(plan.sourcePrerequisites ?? {})) {
    const actual = Bun.SHA256.hash(landLiveBytesV1(join(workspace, path)), "hex");
    if (actual !== expected) throw new Error("Reviewed source prerequisite changed: " + JSON.stringify({ path, expected, actual }));
  }
  const sourceRoot = join(root, input);
  const dirs = readdirSync(sourceRoot).sort();
  if (dirs.length !== plan.stages.length || dirs.some(name => !/^[0-9]{2}$/u.test(name))) throw new Error("Unexpected source stage parts");
  const sources = dirs.map(name => landChangesetV1(join(sourceRoot, name)));
  for (const [index, source] of sources.entries()) {
    const planned = new Map<string, { before: string | null; after: string | null; bytes: number }>(
      plan.stages[index].map((row: { path: string }) => [row.path, row]),
    );
    if (planned.size !== source.entries.length || planned.size !== plan.stages[index].length) {
      throw new Error("Source stage entry count disagrees with audited plan: " + source.stage.id);
    }
    for (const entry of source.entries) {
      const expected = planned.get(entry.path);
      if (!expected || entry.base !== expected.before || entry.after !== expected.after
          || (source.bytes.get(entry.path)?.byteLength ?? 0) !== expected.bytes) {
        throw new Error("Source stage disagrees with audited plan: " + entry.path);
      }
    }
  }
  const closure = landClosureIdentityV1(sources);
  if (frozenClosure !== undefined && closure !== frozenClosure) throw Error("Frozen staged closure differs from its receipt");
  if (output === "sources") {
    const sourceProblems = sources.flatMap(source => landBaseProblemsV1(workspace, source));
    const managedLocks = Object.entries(plan.managedLockBases);
    const lockProblems = managedLocks.flatMap(([path, expected]) => {
      let live: string;
      try {
        live = Bun.SHA256.hash(landLiveBytesV1(join(workspace, path)), "hex");
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
        live = "-";
      }
      return live === expected ? [] : [{ path, expected, live }];
    });
    if (sources.some(source => source.stage.closure !== closure) || sourceProblems.length || lockProblems.length) {
      throw new Error("Source stage closure or bases changed: " + JSON.stringify({ sources: sourceProblems, locks: lockProblems }));
    }
    console.log(JSON.stringify({ planPin, closure, sourceEntries: sources.reduce((sum, source) => sum + source.entries.length, 0), managedLocks: managedLocks.length }));
    return;
  }
  const lockRoot = join(root, output);
  const first = landChangesetV1(lockRoot);
  const group = first.stage.lockGroup;
  const parts = join(lockRoot, "parts");
  const children = existsSync(parts) ? readdirSync(parts).sort((a,b) => Number(a) - Number(b)) : [];
  if (JSON.stringify(children) !== JSON.stringify(Array.from({ length: group ? group.count - 1 : 0 }, (_, index) => String(index + 1)))) {
    throw new Error("Lock output contains missing or unexpected slices");
  }
  const lockDirectories = [lockRoot, ...children.map(name => join(parts, name))];
  const locks = [first, ...lockDirectories.slice(1).map(directory => landChangesetV1(directory))];
  const closedLock = landClosedLockV1([...sources, ...locks]);
  if (closedLock !== first) throw new Error("Native lock receipt does not bind the exact source closure and every lock slice");
  if (mode === undefined && !await landClosureSourcesV1(workspace, closedLock.stage, readLandPolicyV1(), signal)) {
    throw new Error("Native Cargo manifest inventory or pinned source bytes differ from the lock receipt");
  }
  const receipts = Object.fromEntries(sources.map(source => [source.stage.id, landStageReceiptV1(source)]));
  if (sources.some(source => source.stage.closure !== closure) || locks.some(lock =>
      lock.stage.closure !== closure || JSON.stringify(lock.stage.after) !== JSON.stringify(Object.keys(receipts))
      || JSON.stringify(lock.stage.requires) !== JSON.stringify(receipts))) {
    throw new Error("Lock receipt does not bind the exact source batch");
  }
  const audited = new Map(Object.entries(plan.managedLockBases));
  const lockEntries = locks.flatMap(lock => lock.entries);
  for (const entry of lockEntries) {
    if (audited.has(entry.path) && audited.get(entry.path) !== (entry.base ?? "-")) {
      throw new Error("Lock output starts from a different managed base: " + entry.path);
    }
  }
  const locksWritten = lockEntries.map(entry => entry.path);
  if (locksWritten.some(path => path !== "Cargo.lock" && !path.endsWith("/Cargo.lock")) || new Set(locksWritten).size !== locksWritten.length) {
    throw new Error("Lock stage owns a non-lock input or repeats a path");
  }
  const nativeCustody = frozenDigest && input === "am" && output === "anw" ? readBimNativeLockCustodyV1(original, root, {
    input, output, planPin: planPin!, sourceCut: frozenDigest, anchorPin: frozen![2]!,
    paths: lockDirectories, entries: lockEntries,
  }) : undefined;
  const extra = locksWritten.filter(path => !audited.has(path));
  const omitted = [...audited.keys()].filter(path => !locksWritten.includes(path));
  const stagePin = (directory: string) => Bun.SHA256.hash(readFileSync(join(directory, "stage.json")), "hex");
  const lockStagePins = lockDirectories.map((directory, index) => ({ id: locks[index]!.stage.id, sha256: stagePin(directory) }));
  const review = describeBimLockReviewV1({ planPin, closure, lockStagePins, extra, omitted }, reviewed);
  const stageDirectories = [...dirs.map(name => join(sourceRoot, name)), ...lockDirectories];
  const applied = [...sources, ...locks];
  if (mode === "snapshot-selection") {
    const followup = join(root, "rf");
    const stage = landChangesetV1(followup);
    const expected = new Map(deferredRenderer.reviews.map(({ path, before, after }) => [path, [before, after]]));
    if (stage.entries.length !== expected.size || stage.entries.some(entry => {
      const row = expected.get(entry.path);
      return !row || row[0] !== entry.base || row[1] !== entry.after;
    })) {
      throw new Error("Renderer follow-up differs from verified release inputs");
    }
    applied.push(stage);
    stageDirectories.push(followup);
  }
  const base = mode !== undefined
    ? applied.flatMap(stage => stage.entries.flatMap((entry) => {
        let live: string | null;
        try {
          live = Bun.SHA256.hash(landLiveBytesV1(join(workspace, entry.path)), "hex");
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
          live = null;
        }
        return live === entry.after ? [] : [{ path: entry.path, expected: entry.after, actual: live }];
      }))
    : applied.flatMap(stage => landBaseProblemsV1(workspace, stage));
  const accepted = base.length === 0 && review.accepted;
  const reportFile = join(root, bimLockReportNameV1(output!, mode ?? "pre-landing", Boolean(frozenDigest), accepted));
  const report = { planPin, closure, ...(frozenDigest ? { frozenSourceCut: frozenDigest } : {}), mode: mode ?? "pre-landing", base, receipts, lockDirectories, lockStagePins, locksWritten, extra, omitted, ...review, accepted, ...(nativeCustody ? { nativeCustody } : {}), sourcePins: Object.keys(first.stage.sourcePins ?? {}).length };
  const temporary = reportFile + "." + randomUUID().slice(0, 8) + ".tmp";
  writeFileSync(temporary, JSON.stringify(report, null, 2) + "\n", { flag: "wx" });
  try { renameSync(temporary, reportFile); } finally { rmSync(temporary, { force: true }); }
  console.log(JSON.stringify({
    planPin, closure, lockParts: children, base: base.slice(0, 10), extra: extra.slice(0, 10), omitted: omitted.slice(0, 10),
    baseCount: base.length, extraCount: extra.length, omittedCount: omitted.length, ...review, accepted, reportFile,
  }, null, 2));
  process.exitCode = accepted ? 0 : 1;
  if (mode === "snapshot-selection" && process.exitCode === 0) {
    const selection = {
      version: 1,
      stages: applied.map((stage, index) => ({
        id: stage.stage.id,
        sha256: stagePin(stageDirectories[index]!),
      })),
      entries: applied.flatMap(stage => stage.entries.map(({ path, base, after }) => ({ path, base, after }))),
      ...(plan.sourcePrerequisites === undefined ? {} : { prerequisites: Object.entries(plan.sourcePrerequisites).map(([path, sha256]) => ({ path, sha256 })) }),
    };
    if (new Set(selection.entries.map(entry => entry.path)).size !== selection.entries.length) {
      throw new Error("Release outcome contains duplicate source paths");
    }
    const bytes = Buffer.from(JSON.stringify(selection) + "\n");
    const file = join(root, "bim-snapshot-selection.json");
    writeFileSync(file, bytes, { flag: "wx" });
    console.log(JSON.stringify({ file, sha256: Bun.SHA256.hash(bytes, "hex"), stages: selection.stages.length, prerequisites: selection.prerequisites?.length ?? 0 }));
  }
}

const original = process.cwd();
if (frozen) {
  const receipt = readFileSync(frozen[1]!);
  if (Bun.SHA256.hash(receipt, "hex") !== frozen[2]) throw Error("Frozen source custody receipt differs from its pin");
  const anchor = JSON.parse(receipt.toString("utf8"));
  if (anchor?.schema !== "semio.bim.frozen-lock-input/v1" || anchor.planPin !== planPin || anchor.stage !== input || (output !== "sources" && anchor.output !== output) || !/^[a-f0-9]{64}$/u.test(anchor.sourceCut ?? "") || !/^[a-f0-9]{64}$/u.test(anchor.closure ?? "")) throw Error("Frozen source custody differs from the requested lock");
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("Frozen lock verification cancelled"));
  process.once("SIGINT",cancel);
  process.once("SIGTERM",cancel);
  try {
    await withExistingCheckoutSnapshotV1(original,anchor.snapshot,controller.signal,async snapshot=>{
      if (snapshot.digest !== anchor.sourceCut) throw Error("Held source generation differs from its frozen pin");
      await verify(snapshot.root, snapshot.digest, anchor.closure, controller.signal);
    });
  } finally { process.off("SIGINT",cancel); process.off("SIGTERM",cancel); }
} else await verify(original);
