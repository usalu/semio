import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { lstat, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { bimIfcPreviewReviewPinV1, bimReleaseFollowupCountV1, bimReleaseToolingReviewPinV1, runBimSourceHandoffV1 } from "./bim-candidate-source-run.ts";
import { assertApprovedBimLockReviewV1 } from "./bim-lock-review.ts";
import { runBimLockContinuationV1, withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";

const digest = /^[a-f0-9]{64}$/u;
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const parse = (bytes: Uint8Array) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));

export const establishedNativeFollowups = [
  "98b588b81ea899bf8f5b2b37a97c02365475702375dfc5f8fabdaffed04ec05b",
  "d553495f76dce2c8c44c590237d1d4f07ee74830bc657ce5dba720f511d8d277",
  "5caf447622c3d7a9af5950e80bb6f2a64107b26ed11483c9ef440061f98f2d01",
  "725b86116cd4d356cf83ade3930fafcd55ff412924fec694d23027c7d5743044",
  "04e9dc162302938e9ac5c8cece7677aa3c576c85abf07ed7ed43d70dddf82c6f",
] as const;

export const predecessor = {
  selectionPin: "6690b3876bea25e0b5703749252946b5642a145ee20c7ef5ef94bf6b4f357340",
  runnerPin: "d0d58902896b393bcaffd5acc85fef2f0276619b9ae5b966c7770d945c59e0ac",
} as const;

/** 🧾 Keeps the native and packaging layers while replacing the reviewed product source layer. */
export function successorSourceLayers(folder: string, reviewPin: string) {
  assert.match(reviewPin, digest);
  const root = join(folder, "🗑️generated");
  const rows = [
    [join(root, "sheet-draft-1625.json"), "dc1761f0bd0d5089b86dd94728fcf68555a7ece1ac9e96af2842c49451144190", "bim-candidate-source-1625.json"],
    [join(folder, "bim-dxf-cargo-layer-review-1739.json"), "38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c", "bim-candidate-source-1739.json"],
    [join(root, "bim-dxf-mounted-cancel-merged.json"), "5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0", "bim-candidate-source-mounted-dxf.json"],
    [join(folder, "bim-dxf-history-limit-layer-review.json"), "4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3", "bim-candidate-source-dxf-inflate.json"],
    [join(folder, "bim-ifc-header-preview-shared-layer-review.json"), bimIfcPreviewReviewPinV1, "bim-candidate-source-ifc-preview.json"],
    [join(root, "bim-release-successor-review.json"), reviewPin, "bim-candidate-source-outline.json"],
    [join(folder, "bim-tooling-projection-layer-review.json"), bimReleaseToolingReviewPinV1, "bim-candidate-source-release.json"],
  ] as const;
  assert.equal(establishedNativeFollowups.length + rows.length, bimReleaseFollowupCountV1);
  return rows.map(([review, reviewPin, output]) => ({ review, reviewPin, output: join(root, output) }));
}

async function main(args: string[]) {
  const [watcher, anchorPin, successorSelectionPin, extra] = args;
  assert.ok(watcher && runId.test(watcher) && anchorPin && digest.test(anchorPin) &&
    successorSelectionPin && digest.test(successorSelectionPin) && !extra, "Provide the upstream verifier, frozen anchor and successor selection");
  const folder = import.meta.dirname, root = join(folder, "🗑️generated");
  const anchorPath = join(root, "anw-source.json");
  const reportPath = join(root, "bim-lock-verification-frozen-anw-pre-landing.json");
  const selectionPath = join(root, "bim-release-successor-selection.json");
  const runner = join(folder, "bim-release-successor.ts");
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
      assert.equal(previous.runnerPin, predecessor.runnerPin, "Unexpected predecessor");
      const selection = await pinned(selectionPath, successorSelectionPin);
      const runnerPin = sha(await required(runner));
      assert.ok(selection.schema === "semio.bim.release-successor/v1" && selection.anchorPin === anchorPin &&
        selection.verifier === watcher && selection.runnerPin === runnerPin &&
        selection.supersedes === predecessor.selectionPin && digest.test(selection.reviewPin), "Unrecognized successor selection");
      const layers = successorSourceLayers(folder, selection.reviewPin);
      for (const layer of layers) await pinned(layer.review, layer.reviewPin);
      console.log(JSON.stringify({ status: "observing-native-lock-for-successor", verifier: watcher, reviewPin: selection.reviewPin, selectionPin: successorSelectionPin }));
      const result = await runBimLockContinuationV1({ watcher, anchorPin, signal }, {
        async state() {
          const run = parse(await required(join(process.cwd(), ".cache/f/runs", watcher, "run.json")));
          assert.ok(run.id === watcher && run.pid === Number(watcher.split("-")[1]) &&
            typeof run.command === "string" && run.command.includes("bim-native-lock-watch.ts 20261231T160934492Z-52946-eoa579 am anw "), "Unexpected native verifier");
          if (run.state === "running") {
            try { process.kill(run.pid, 0); }
            catch (error) { if ((error as NodeJS.ErrnoException).code !== "EPERM") throw error; }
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
