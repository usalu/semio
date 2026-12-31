import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { lstat, readFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { assertApprovedBimLockReviewV1, bimLockReportNameV1 } from "./bim-lock-review.ts";

const digest = /^[a-f0-9]{64}$/u;
export const bimIfcPreviewReviewPinV1 = "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5";
export const bimViewportOutlineReviewPinV1 = "b5fde0417c467992fa9eaee5bdb3a702f6550cae0ddcc8b554ce88d16dd70636";
export const bimReleaseFollowupCountV1 = 12;
export const bimReleaseToolingReviewPinV1 = "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b";
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
type Layer = Readonly<{ review: string; reviewPin: string; output: string }>;
type Request = Readonly<{
  root: string; anchorPath: string; anchorPin: string; reportPath: string; reportPin: string;
  reviewPin: string; followups: readonly string[]; layers: readonly Layer[]; signal: AbortSignal;
}>;
type Ports = Readonly<{
  read(path: string): Promise<Uint8Array | undefined>;
  execute(script: string, args: string[]): Promise<void>;
}>;
type Source = Readonly<{
  schema: string; digest: string; origin: string; root: string; sourceCut: string; closure: string;
  reportPin: string; reviewPin: string; followups: readonly string[];
  sourceLayer?: Readonly<{ parentReceipt: string; parentDigest: string; reviewReceipt: string; receipt: string; closure: string }>;
}>;
const parse = (bytes: Uint8Array) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));

/** 🧱 Assembles a reviewed frozen batch and applies each exact source layer once, including on retry. */
export async function runBimSourceHandoffV1(input: Request, ports: Ports) {
  const { root, anchorPath, anchorPin, reportPath, reportPin, reviewPin, followups, layers, signal } = input;
  const basePath = join(root, "bim-candidate-source.json");
  const outputs = [basePath, ...layers.map(layer => layer.output)];
  const inputs = [anchorPath, reportPath, ...layers.map(layer => layer.review)];
  assert.ok(isAbsolute(root) && outputs.every(path => isAbsolute(path) && dirname(path) === root && path.endsWith(".json") && !inputs.includes(path)) &&
    new Set(outputs).size === outputs.length && followups.length === 5 && [anchorPin, reportPin, reviewPin, ...followups, ...layers.map(layer => layer.reviewPin)].every(pin => digest.test(pin)),
    "Invalid BIM source handoff paths or pins");
  const pinned = async (path: string, pin: string, label: string) => {
    signal.throwIfAborted();
    const bytes = await ports.read(path);
    assert.ok(bytes && sha(bytes) === pin, label + " digest changed or is unavailable");
    return parse(bytes);
  };
  const anchor = await pinned(anchorPath, anchorPin, "Frozen source receipt");
  assert.ok(anchor.schema === "semio.bim.frozen-lock-input/v1" && anchor.stage === "am" &&
    typeof anchor.output === "string" && /^[a-z0-9-]{1,14}$/u.test(anchor.output) && [anchor.sourceCut, anchor.closure, anchor.planPin].every(pin => digest.test(pin)), "Invalid frozen BIM source receipt");
  const report = await pinned(reportPath, reportPin, "Native lock report");
  assert.ok(report.mode === "pre-landing" && report.frozenSourceCut === anchor.sourceCut && report.planPin === anchor.planPin &&
    report.closure === anchor.closure && Array.isArray(report.base) && report.base.length === 0 &&
    report.lockDirectories?.[0] === join(root, anchor.output), "Lock report does not match the frozen BIM source");
  assertApprovedBimLockReviewV1(report, reviewPin);
  for (const layer of layers) await pinned(layer.review, layer.reviewPin, "Review");
  const existing = await Promise.all(outputs.map(path => ports.read(path)));
  const missing = existing.indexOf(undefined);
  assert.ok(missing < 0 || existing.slice(missing).every(value => value === undefined), "A cached BIM source layer has no parent receipt");

  const receive = async (path: string, script: string, args: string[]) => {
    signal.throwIfAborted();
    let bytes = await ports.read(path);
    if (!bytes) {
      await ports.execute(script, args);
      signal.throwIfAborted();
      bytes = await ports.read(path);
    }
    assert.ok(bytes, "A stage completed without a source receipt");
    const source: Source = parse(bytes);
    assert.ok(source.schema === "semio.bim.candidate-source/v1" && isAbsolute(source.origin) && isAbsolute(source.root) &&
      digest.test(source.digest) && source.sourceCut === anchor.sourceCut && source.closure === anchor.closure &&
      source.reviewPin === reviewPin && source.reportPin === reportPin && Array.isArray(source.followups), "Source receipt does not match the reviewed release");
    return { path, pin: sha(bytes), source };
  };
  let parent = await receive(basePath, "bim-candidate-assembly.ts",
    ["--capture", anchorPath, anchorPin, reportPin, reviewPin, ...followups.slice(2)]);
  assert.deepEqual(parent.source.followups, followups, "Base source receipt has different prerequisite stages");
  assert.equal(parent.source.sourceLayer, undefined, "Expected the base candidate source receipt");
  for (const layer of layers) {
    const next = await receive(layer.output, "bim-candidate-layer.ts", [parent.path, parent.pin, layer.review, layer.reviewPin, layer.output]);
    const proof = next.source.sourceLayer;
    assert.ok(proof?.parentReceipt === parent.pin && proof.parentDigest === parent.source.digest &&
      proof.reviewReceipt === layer.reviewPin && digest.test(proof.receipt) && digest.test(proof.closure), "Candidate receipt does not match the exact source layer");
    assert.deepEqual(next.source.followups, [...parent.source.followups, proof.receipt], "Layer receipt does not bind the exact prerequisite stages");
    parent = next;
  }
  signal.throwIfAborted();
  return parent;
}

async function main() {
  const [anchorPin, reportPin, reviewPin, extra] = process.argv.slice(2);
  assert.ok(anchorPin && reportPin && reviewPin && !extra, "Provide the frozen source, native lock report and approved review SHA-256 pins");
  const root = join(import.meta.dirname, "🗑️generated");
  const controller = new AbortController();
  const { signal } = controller;
  const stop = () => controller.abort(new Error("BIM source handoff cancelled"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    const result = await runBimSourceHandoffV1({
      root, anchorPath: join(root, "anw-source.json"), anchorPin,
      reportPath: join(root, bimLockReportNameV1("anw", "pre-landing", true, true)), reportPin, reviewPin,
      followups: [
        "98b588b81ea899bf8f5b2b37a97c02365475702375dfc5f8fabdaffed04ec05b",
        "d553495f76dce2c8c44c590237d1d4f07ee74830bc657ce5dba720f511d8d277",
        "5caf447622c3d7a9af5950e80bb6f2a64107b26ed11483c9ef440061f98f2d01",
        "725b86116cd4d356cf83ade3930fafcd55ff412924fec694d23027c7d5743044",
        "04e9dc162302938e9ac5c8cece7677aa3c576c85abf07ed7ed43d70dddf82c6f",
      ],
      layers: [
        { review: join(root, "sheet-draft-1625.json"), reviewPin: "dc1761f0bd0d5089b86dd94728fcf68555a7ece1ac9e96af2842c49451144190", output: join(root, "bim-candidate-source-1625.json") },
        { review: join(import.meta.dirname, "bim-dxf-cargo-layer-review-1739.json"), reviewPin: "38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c", output: join(root, "bim-candidate-source-1739.json") },
        { review: join(root, "bim-dxf-mounted-cancel-merged.json"), reviewPin: "5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0", output: join(root, "bim-candidate-source-mounted-dxf.json") },
        { review: join(import.meta.dirname, "bim-dxf-history-limit-layer-review.json"), reviewPin: "4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3", output: join(root, "bim-candidate-source-dxf-inflate.json") },
        { review: join(import.meta.dirname, "bim-ifc-header-preview-shared-layer-review.json"), reviewPin: bimIfcPreviewReviewPinV1, output: join(root, "bim-candidate-source-ifc-preview.json") },
        { review: join(import.meta.dirname, "bim-outline-section-release-trial-review.json"), reviewPin: bimViewportOutlineReviewPinV1, output: join(root, "bim-candidate-source-outline.json") },
        { review: join(import.meta.dirname, "bim-tooling-projection-layer-review.json"), reviewPin: bimReleaseToolingReviewPinV1, output: join(root, "bim-candidate-source-release.json") },
      ],
      signal,
    }, {
      async read(path) {
        try {
          assert.ok((await lstat(path)).isFile(), "Expected an owned physical source receipt");
          return await readFile(path, { signal });
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
          throw error;
        }
      },
      async execute(script, args) {
        signal.throwIfAborted();
        const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(import.meta.dirname, script), ...args],
          { signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" } });
        const status = await new Promise<number | null>((done, fail) => {
          child.once("error", fail);
          child.once("close", done);
        });
        assert.equal(status, 0, "BIM source stage failed: " + script);
      },
    });
    console.log(JSON.stringify({ receipt: result.path, sha256: result.pin, digest: result.source.digest }));
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}
if (import.meta.main) await main();
