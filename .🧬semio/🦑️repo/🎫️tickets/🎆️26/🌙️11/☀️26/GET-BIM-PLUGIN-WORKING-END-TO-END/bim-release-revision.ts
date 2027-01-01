import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { runBimSourceHandoffV1 } from "./bim-candidate-source-run.ts";
import { assertApprovedBimLockReviewV1 } from "./bim-lock-review.ts";
import { runBimLockContinuationV1, withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";

const digest = /^[a-f0-9]{64}$/u;
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const parse = (bytes: Uint8Array) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));

import { establishedNativeFollowups, predecessor, successorSourceLayers } from "./bim-release-successor.ts";

async function main(args: string[]) {
  const [watcher, anchorPin, revision, successorSelectionPin, extra] = args;
  assert.ok(watcher && runId.test(watcher) && anchorPin && digest.test(anchorPin) &&
    revision && /^r[0-9]{2}$/.test(revision) && successorSelectionPin && digest.test(successorSelectionPin) && !extra, "Provide the upstream verifier, frozen anchor, revision and successor selection");
  const folder = import.meta.dirname, root = join(folder, "🗑️generated");
  const anchorPath = join(root, "anw-source.json");
  const reportPath = join(root, "bim-lock-verification-frozen-anw-pre-landing.json");
  const selectionPath = join(root, "bim-release-selection-" + revision + ".json");
  const reviewedPath = join(root, "bim-release-review-" + revision + ".json");
  const runner = join(folder, "bim-release-revision.ts");
  const nativeInputs = { runner: join(folder, "bim-candidate-source-run.ts"), selection: join(root, "bim-lock-continuation-selection.json") };
  const controller = new AbortController();
  const { signal } = controller;
  const stop = () => controller.abort(new Error("BIM release successor cancelled"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  const read = async (path: string) => {
    signal.throwIfAborted();
    try {
      assert.ok((await lstat(path)).isFile(), "Expected an owned physical file");
      return await readFile(path, { signal });
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
      throw error;
    }
  };
  const required = async (path: string) => {
    const bytes = await read(path);
    assert.ok(bytes, "Missing release input " + path);
    return bytes;
  };
  const pinned = async (path: string, pin: string) => {
    const bytes = await required(path);
    assert.equal(sha(bytes), pin, "Release input changed: " + path);
    return parse(bytes);
  };
  const child = async (script: string, parameters: string[]) => {
    signal.throwIfAborted();
    const processChild = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(folder, script), ...parameters],
      { signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" } });
    const status = await new Promise<number | null>((resolve, reject) => {
      processChild.once("error", reject);
      processChild.once("close", resolve);
    });
    assert.equal(status, 0, "Guarded BIM stage failed: " + script);
  };
  try {
    await withBimContinuationLeaseV1(join(root, "bim-lock-continuation-owner"), async () => {
      assert.equal(sha(await required(nativeInputs.runner)), predecessor.runnerPin, "Predecessor runner changed");
      const previous = await pinned(nativeInputs.selection, predecessor.selectionPin);
      const firstSuccessor = await pinned(join(root, "bim-release-successor-selection.json"), "e8064ccb3677ffa72bf008cc392126214abcd85c49a4c58714205bf38d6b641f");
      assert.equal(sha(await required(join(folder, "bim-release-successor.ts"))), firstSuccessor.runnerPin, "Original successor runner changed");
      assert.equal(previous.runnerPin, predecessor.runnerPin, "Unexpected predecessor");
      const selection = await pinned(selectionPath, successorSelectionPin);
      const runnerPin = sha(await required(runner));
      assert.ok(selection.schema === "semio.bim.release-revision/v1" && selection.anchorPin === anchorPin && selection.revision === revision &&
        selection.verifier === watcher && selection.runnerPin === runnerPin &&
        typeof selection.supersedes === "object" && selection.supersedes && digest.test(selection.supersedes.pin) &&
        /^bim-release-(successor-selection|selection-r[0-9]{2})\.json$/.test(selection.supersedes.name) &&
        digest.test(selection.reviewPin), "Unrecognized successor selection");
      const parent = await pinned(join(root, selection.supersedes.name), selection.supersedes.pin);
      assert.ok(parent.anchorPin === anchorPin && parent.verifier === watcher &&
        (parent.schema === "semio.bim.release-successor/v1" || parent.schema === "semio.bim.release-revision/v1"), "Successor does not amend the same native cohort");
      const layers = successorSourceLayers(folder, selection.reviewPin).map(layer =>
        layer.output === join(root, "bim-candidate-source-outline.json") ? { ...layer, review: reviewedPath } : layer
      );
      for (const layer of layers) await pinned(layer.review, layer.reviewPin);
      console.log(JSON.stringify({ status: "observing-native-lock-for-successor", verifier: watcher, reviewPin: selection.reviewPin, selectionPin: successorSelectionPin }));
      const result = await runBimLockContinuationV1({ watcher, anchorPin, signal }, {
        async state() {
          const run = parse(await required(join(process.cwd(), ".cache/f/runs", watcher, "run.json")));
          assert.ok(run.id === watcher && run.pid === Number(watcher.split("-")[1]) &&
            typeof run.command === "string" && run.command.includes("bim-native-lock-watch.ts 20261231T160934492Z-52946-eoa579 am anw "), "Unexpected native verifier");
          if (run.state === "running") {
            try { process.kill(run.pid, 0); }
            catch (error) {
              if ((error as NodeJS.ErrnoException).code !== "EPERM") {
                const latest = parse(await required(join(process.cwd(), ".cache/f/runs", watcher, "run.json")));
                if (latest.id === watcher && latest.pid === run.pid && latest.state === "finished")
                  return { state: latest.state, exitCode: latest.exitCode };
                throw error;
              }
            }
          }
          return { state: run.state, exitCode: run.exitCode };
        },
        async anchor() {
          const a = await pinned(anchorPath, anchorPin);
          assert.ok(a.schema === "semio.bim.frozen-lock-input/v1" && a.stage === "am" && a.output === "anw" &&
            [a.sourceCut, a.closure, a.planPin].every(value => digest.test(value)), "Unexpected native anchor");
          return { pin: anchorPin, sourceCut: a.sourceCut, closure: a.closure, planPin: a.planPin };
        },
        async selection() {
          const current = await pinned(selectionPath, successorSelectionPin);
          return { pin: successorSelectionPin, runnerPin: current.runnerPin };
        },
        async runnerPin() { return sha(await required(runner)); },
        async report(anchor) {
          const bytes = await read(reportPath);
          if (!bytes) return undefined;
          const report = parse(bytes);
          assert.ok(report.mode === "pre-landing" && report.frozenSourceCut === anchor.sourceCut &&
            report.closure === anchor.closure && report.planPin === anchor.planPin && Array.isArray(report.base) &&
            report.base.length === 0 && report.lockDirectories?.[0] === join(root, "anw"), "Native report differs from anchor");
          assertApprovedBimLockReviewV1(report, report.reviewPin);
          return { pin: sha(bytes), reviewPin: report.reviewPin, accepted: report.accepted };
        },
        wait: () => delay(15_000, undefined, { signal }),
        async source(anchorPin, reportPin, reviewPin) {
          const source = await runBimSourceHandoffV1({
            root, anchorPath, anchorPin, reportPath, reportPin, reviewPin,
            followups: establishedNativeFollowups, layers, signal,
          }, { read, execute: child });
          return source.pin;
        },
        artifacts: pin => child("bim-candidate-artifacts.ts", [pin]),
      });
      console.log(JSON.stringify({ status: "candidate-artifacts-ready", ...result }));
      await child("bim-candidate-evidence.ts", [result.sourcePin]);
      console.log(JSON.stringify({ status: "candidate-evidence-ready", sourcePin: result.sourcePin }));
    });
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}

if (import.meta.main) await main(process.argv.slice(2));
