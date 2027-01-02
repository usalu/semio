import assert from "node:assert/strict";
import { lstat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { argumentsV1, withAcceptanceSourceCutV1 } from "./bim-acceptance-runner.mjs";
import { captureScopedBrowserSuiteV1 } from "./bim-scoped-browser-suite.ts";
import { withBimBrowserRuntimeV1 } from "./bim-browser-runtime.ts";
import { bimArtifactReceiptPathsV1, collectBimCandidateArtifactsV1, type BimCandidateSourceOptionsV1 } from "./bim-candidate-artifacts.ts";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";
import { readBimReleaseEvidenceFileV1 } from "./bim-candidate-evidence.ts";
import { bimCombinedScheduleIntentV1 } from "./bim-final-source.ts";
import { bimPagesDestinationV1 } from "./bim-pages-destination.ts";

const digest = /^[a-f0-9]{64}$/u;
const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
type BrowserScope<Result> = Readonly<{
  name: string;
  files: readonly string[];
  checkResults(value: unknown): Result;
}>;

const hash = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");

/** 📋 Runs an isolated browser scenario against already sealed candidate artifacts. */
export async function runBimScopedCandidateProofV1<Result>(sourcePin: string, candidatePin: string, signal: AbortSignal, scope: BrowserScope<Result>, options?: BimCandidateSourceOptionsV1) {
  assert.ok(options?.sourceIntent === undefined || options.sourceIntent === bimCombinedScheduleIntentV1, "Invalid BIM source intent");
  const { name, files, checkResults } = scope;
  assert.match(name, /^[a-z][a-z0-9-]*$/, "Expected a scoped BIM scenario name");
  const script = "bim-" + name + "-browser.ts";
  assert.ok(files.includes(script), "The scenario entry script must be captured");
  signal.throwIfAborted();
  assert.match(sourcePin, digest);
  assert.match(candidatePin, digest);
  const { baselinePin } = bimPagesDestinationV1(generated);
  const required = bimArtifactReceiptPathsV1(generated, sourcePin, baselinePin);
  for (const [phase, path] of Object.entries(required)) {
    const present = await lstat(path).then(info => info.isFile(), error => {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return false;
      throw error;
    });
    assert.ok(present, name + " requires an existing sealed candidate " + phase + " receipt");
  }

  const artifact = await collectBimCandidateArtifactsV1(sourcePin, signal, options);
  assert.equal(artifact.candidatePin, candidatePin, "Unexpected compact BIM candidate");
  const parsed = argumentsV1(artifact.browserArgs);
  const sourceRoot = parsed["--source-root"];
  const opts = { ...parsed, pagesFull: false, worldFormats: false, houseSheetsBcf: false,
    scenarios: [{ name, script, example: "" }],
  };
  const workspace = process.cwd();
  const snapshots = await import(pathToFileURL(resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
  const result = await withAcceptanceSourceCutV1(artifact.sourceOrigin, sourceRoot, artifact.sourceCut, signal,
    (origin: string, _root: string, holdSignal: AbortSignal, body: (snapshot: unknown) => unknown) =>
      snapshots.withVerifiedCheckoutSnapshotV1({ workspace: origin, digest: artifact.sourceCut, signal: holdSignal, immutableFiles: true }, body),
    () => withBimBrowserRuntimeV1({ sourceRoot, sourceCut: artifact.sourceCut, buildPath: artifact.build.path,
      buildPin: artifact.build.pin, signal }, async runtime => {
      const suite = await captureScopedBrowserSuiteV1({ folder: generated, sourceRoot, supportRoot: ticket,
        paths: files, runtime, signal });
      try {
        const runner = await import(pathToFileURL(join(suite.root, "bim-acceptance-runner.mjs")).href);
        const session = await runner.runAcceptanceSessionV1({ ...opts, runtimeRoot: suite.runtimeRoot }, signal,
          { suite, outputRoot: generated });
        await suite.verify();
        const browserReceipt = join(session.folder, name, name + "-result.json");
        const bytes = await readBimReleaseEvidenceFileV1(browserReceipt, signal);
        assert.ok(bytes && bytes.length <= 65_536, "Expected bounded physical scoped browser result");
        const receipt = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
        assert.equal(receipt.component, artifact.componentSha256, "Scoped browser result has a different component");
        const results = checkResults(receipt.results);
        const proof = {
          schema: "bim-" + name + "-scoped-proof/v1", sourcePin, candidatePin, sourceCut: artifact.sourceCut,
          buildPin: artifact.build.pin, componentSha256: artifact.componentSha256, releaseSha256: artifact.releaseSha256,
          scopeInputsSha256: suite.digest, browserResultSha256: hash(bytes),
          inputs: suite.manifest.files, results,
        };
        const path = join(session.folder, name + "-scoped-proof.json");
        const pin = await publishBimCandidateReceiptV1(path, proof, signal);
        return { path, pin, folder: session.folder, results };
      } finally { await suite.close(); }
    }));
  return result;
}
