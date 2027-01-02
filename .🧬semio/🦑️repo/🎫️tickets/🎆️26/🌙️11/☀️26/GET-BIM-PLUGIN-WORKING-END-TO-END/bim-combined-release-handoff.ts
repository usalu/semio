import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { isAbsolute, join, resolve } from "node:path";
import { bimCombinedScheduleIntentV1 } from "./bim-final-source.ts";
import { collectBimCandidateArtifactsV1 } from "./bim-candidate-artifacts.ts";
import { readBimReleaseEvidenceFileV1 } from "./bim-candidate-evidence.ts";
import { withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";
import { bimPagesDestinationV1 } from "./bim-pages-destination.ts";
import { promoteBimPagesWithVerifiedEvidenceV1 } from "./bim-pages-promotion.ts";
import { verifyBimCandidateMountedDxfV1 } from "./bim-candidate-mounted-dxf.ts";
import { publishExtendedIfcScopeEvidenceV1, readExtendedIfcScopeEvidenceV1, extendedIfcReviewPinV1 } from "./bim-ifc-extended-scope-evidence.ts";
import { publishVerifiedIfcScopeEvidenceV1, readVerifiedIfcScopeEvidenceV1, type IfcScopeRuntimeV1 } from "./bim-ifc-scope-evidence.ts";
import { ifcColumnPlacementProofV1 } from "./bim-ifc-column-placement-proof.ts";
import { ifcSlabPlacementProofV1 } from "./bim-ifc-slab-placement-proof.ts";
import { sectionPaginationProofV1 } from "./bim-section-pagination-proof.ts";
import { ifcWallBodyProofV1 } from "./bim-ifc-wall-body-proof.ts";
import { ifcBeamBodyProofV1 } from "./bim-ifc-beam-body-proof.ts";
import { ifcOpeningBodyProofV1 } from "./bim-ifc-opening-body-proof.ts";
import { ifcRoofBodyProofV1 } from "./bim-ifc-roof-body-proof.ts";
import { ifcLturnProofV1 } from "./bim-ifc-lturn-proof.ts";
import { ifcStoreyProofV1 } from "./bim-ifc-storey-proof.ts";
import { scopedBimRouteCheckpointPathV1, scopedBimRouteProofV1, verifyScopedRouteCheckpointV1 } from "./bim-scoped-route-proof.ts";
import { inspectLturnRoutePlanV1 } from "./bim-ifc-lturn-route-plan.ts";
import { runCombinedSourceHandoffWithWatchLeaseV1 } from "./bim-combined-source-handoff.ts";

const digest = /^[0-9a-f]{64}$/u;
const sourceOptions = { sourceIntent: bimCombinedScheduleIntentV1 };
type Pointer = Readonly<{ path: string; pin: string }>;
type Input = Readonly<{ root: string; sourcePin: string; signal: AbortSignal }>;
type ScopeInput = Input & Readonly<{ candidatePin: string; buildPin: string; runtime: IfcScopeRuntimeV1 }>;
type Artifacts = IfcScopeRuntimeV1 & Readonly<{ candidatePin: string; build: { pin: string }; suiteProfile: string }>;
type Ports = Readonly<{
  artifacts(sourcePin: string, intent: typeof bimCombinedScheduleIntentV1): Promise<Artifacts>;
  ifc(input: ScopeInput): Promise<Pointer>;
  route(input: ScopeInput): Promise<Pointer>;
  evidence(sourcePin: string): Promise<void>;
}>;

function verifiedPointer(pointer: Pointer) {
  assert.ok(isAbsolute(pointer.path) && digest.test(pointer.pin), "Invalid combined acceptance proof");
  return pointer;
}

/** 🧪 Collects the sealed candidate and all combined proofs before the visual review is produced. */
export async function runBimCombinedAcceptanceV1(input: Input, ports: Ports) {
  const { root, sourcePin, signal } = input;
  signal.throwIfAborted();
  assert.ok(isAbsolute(root) && resolve(root) === root && digest.test(sourcePin), "Expected exact combined source");
  const artifact = await ports.artifacts(sourcePin, bimCombinedScheduleIntentV1);
  signal.throwIfAborted();
  assert.equal(artifact.suiteProfile, "schedule-outline");
  const { candidatePin, build: { pin: buildPin }, sourceCut, componentSha256, releaseSha256 } = artifact;
  assert.ok([candidatePin, buildPin, sourceCut, componentSha256, releaseSha256].every(pin => typeof pin === "string" && digest.test(pin)), "Invalid combined sealed runtime");
  const scope = { ...input, candidatePin, buildPin, runtime: { sourceCut, componentSha256, releaseSha256 } };
  const ifc = verifiedPointer(await ports.ifc(scope));
  signal.throwIfAborted();
  const route = verifiedPointer(await ports.route(scope));
  signal.throwIfAborted();
  await ports.evidence(sourcePin);
  signal.throwIfAborted();
  return { sourcePin, candidatePin, buildPin, ifc, route };
}

async function nativeIfcEvidence(input: ScopeInput) {
  const { sourcePin, candidatePin, runtime, signal } = input;
  const read = (path: string) => readBimReleaseEvidenceFileV1(path, signal);
  const extended = { ...input, reviewPin: extendedIfcReviewPinV1 };
  const prior = await readExtendedIfcScopeEvidenceV1(extended, read, { allowMissing: true });
  if (prior) return prior;
  const args = [sourcePin, candidatePin, signal, sourceOptions] as const;
  const original = await readVerifiedIfcScopeEvidenceV1(input, read, { allowMissing: true, expectedRuntime: runtime }) ??
    await publishVerifiedIfcScopeEvidenceV1(input, {
      column: await ifcColumnPlacementProofV1(...args),
      slab: await ifcSlabPlacementProofV1(...args),
      section: await sectionPaginationProofV1(...args),
      wall: await ifcWallBodyProofV1(...args),
      beam: await ifcBeamBodyProofV1(...args),
      opening: await ifcOpeningBodyProofV1(...args),
      roof: await ifcRoofBodyProofV1(...args),
    }, read, runtime);
  const lturn = await ifcLturnProofV1(...args);
  const storey = await ifcStoreyProofV1(...args);
  return publishExtendedIfcScopeEvidenceV1(extended, { original, lturn, storey }, read);
}

async function nativeRouteEvidence(input: ScopeInput) {
  const { sourcePin, candidatePin, runtime, signal } = input;
  const read = (path: string) => readBimReleaseEvidenceFileV1(path, signal);
  return await read(scopedBimRouteCheckpointPathV1(input, runtime)) ?
    verifyScopedRouteCheckpointV1(input, read, { expectedRuntime: runtime }) :
    scopedBimRouteProofV1(sourcePin, candidatePin, signal);
}

async function execute(folder: string, script: string, args: string[], signal: AbortSignal) {
  signal.throwIfAborted();
  const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(folder, script), ...args], {
    signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" },
  });
  const code = await new Promise<number | null>((done, fail) => {
    child.once("error", fail);
    child.once("close", done);
  });
  assert.equal(code, 0, "Combined BIM phase failed " + script);
}

/** 🧰 Stages combined source and acceptance while its caller owns the canonical watch lease. */
export async function runBimCombinedBuildWithWatchLeaseV1({ folder, workspace, previewPin, signal }: {
  folder: string; workspace: string; previewPin: string; signal: AbortSignal;
}) {
  const read = (path: string) => readBimReleaseEvidenceFileV1(path, signal);
  const source = await runCombinedSourceHandoffWithWatchLeaseV1({ folder, workspace, previewPin, signal }, {
    read, execute: (script, args) => execute(folder, script, args, signal), lease: withBimContinuationLeaseV1,
  });
  return runNativeAcceptance(folder, source.sourcePin, signal);
}

function runNativeAcceptance(folder: string, sourcePin: string, signal: AbortSignal) {
  return runBimCombinedAcceptanceV1({ root: join(folder, "🗑️generated"), sourcePin, signal }, {
    artifacts: pin => collectBimCandidateArtifactsV1(pin, signal, sourceOptions),
    ifc: nativeIfcEvidence,
    route: nativeRouteEvidence,
    evidence: pin => execute(folder, "bim-candidate-evidence.ts", [pin, "--source-intent", sourceOptions.sourceIntent], signal),
  });
}

async function main(args: string[]) {
  const [mode, ...rest] = args;
  const folder = import.meta.dirname, root = join(folder, "🗑️generated"), workspace = process.cwd();
  const controller = new AbortController(), { signal } = controller;
  const stop = () => controller.abort(new Error("Combined BIM handoff interrupted"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  const read = (path: string) => readBimReleaseEvidenceFileV1(path, signal);
  const inspect = () => inspectLturnRoutePlanV1(folder, workspace, read, signal, "schedule");
  try {
    if (mode === "--inspect") {
      assert.equal(rest.length, 0);
      console.log(JSON.stringify(await inspect()));
      return;
    }
    await withBimContinuationLeaseV1(join(root, "bim-ifc-successor-watch-owner"), async () => {
      if (mode === "--build" || mode === "--evidence") {
        assert.ok(rest.length === 1 && digest.test(rest[0]!), "Provide the exact preview pin for build or final source pin for evidence");
        const pin = rest[0]!;
        const result = mode === "--build" ?
          await runBimCombinedBuildWithWatchLeaseV1({ folder, workspace, previewPin: pin, signal }) :
          await (async () => {
            const plan = await inspect();
            assert.ok(plan.status === "source-ready" && plan.sourcePin === pin, "Approved combined source receipts are required");
            return runNativeAcceptance(folder, plan.sourcePin, signal);
          })();
        console.log(JSON.stringify({ status: "combined-evidence-ready", ...result }));
        return;
      }
      const [reviewPath, reviewPin, visualPath, visualPin] = rest;
      assert.ok((mode === "--check" || mode === "--apply") && rest.length === 4 && reviewPath && visualPath &&
        reviewPin && visualPin && digest.test(reviewPin) && digest.test(visualPin), "Provide pending review and approved visual verdict paths and pins");
      const review = await read(reviewPath);
      assert.ok(review && Bun.SHA256.hash(review, "hex") === reviewPin, "Pending review differs from its pin");
      const plan = await inspect();
      assert.ok(plan.status === "source-ready" && plan.sourcePin === JSON.parse(review.toString("utf8")).sourcePin, "Approved combined source receipts are required");
      const { baseline, baselinePin, checkout } = bimPagesDestinationV1(root);
      const result = await promoteBimPagesWithVerifiedEvidenceV1({
        root, baseline, baselinePin, checkout, review: { path: reviewPath, pin: reviewPin }, visual: { path: visualPath, pin: visualPin },
        apply: mode === "--apply", signal, ...sourceOptions,
      }, (pin, pointer, operation) => verifyBimCandidateMountedDxfV1(pin, pointer, operation, sourceOptions),
      async (input, evidence, options) => { await verifyScopedRouteCheckpointV1(input, evidence, options); });
      console.log(JSON.stringify(result));
    });
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}

if (import.meta.main) await main(process.argv.slice(2));
