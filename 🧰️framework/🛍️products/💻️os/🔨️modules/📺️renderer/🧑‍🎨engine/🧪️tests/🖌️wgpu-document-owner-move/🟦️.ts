/**
 * 🖌️ The TypeScript twin of `🖱️ui/🧪️tests/📃️document-lease-owner-move/🦀️.rs`. Both read the SAME
 * neutral fixture (`🖱️ui/🧫️fixtures/📃️document-lease-owner-move/🔣️.json`): the Rust law proves the
 * alias-credit behaviour against the live document arena, and this one proves the wgpu frame path
 * actually obeys it — the chrome walk moves the exact owner instead of aliasing, a terminal document
 * cursor releases the chrome step, a superseded frame opportunity is not a recorded renderer fault,
 * the effect-storm budget is charged per round, the browser present loop is bounded by a share of the
 * one ratified interactive ceiling, and the frame build advances one retained Worker turn per callback.
 *
 * Source-scanning is the honest oracle here: every rule lives inside a `wasm32`/GPU-only frame path
 * that no unit harness can construct, and the sources ARE the contract (ticket
 * 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-blank-paint-2026-09-12.md`).
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import { parseRetainedCloneGrant } from "@semio-tech/value-ts/retained-clone/wire";
import { retainedCloneWireSchema as grantSchema } from "@semio-tech/value-ts/retained-clone/wire/schema";
import laws from "../🧫️fixtures/🖌️wgpu-document-owner-move/🔣️.json";
import { readModuleTreeSource, sliceModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";

const suiteRoot = dirname(fileURLToPath(import.meta.url));
const engineRoot = resolve(suiteRoot, "../..");
const fixture = JSON.parse(readFileSync(resolve(suiteRoot, laws.fixture), "utf8")) as {
  readonly aliasCapacity: number;
  readonly publishedAliases: number;
  readonly aliasReads: { readonly admitted: number; readonly refusedAt: number; readonly refusal: string };
  readonly ownerMove: { readonly reads: number; readonly refusals: number };
  readonly ingressRefusals: readonly { readonly fault: string; readonly terminal: boolean }[];
  readonly frameOpportunity: readonly { readonly condition: string; readonly verdict: string }[];
  readonly effectStorm: { readonly budget: number; readonly chargedPer: string };
  readonly terminalCursor: Record<string, string>;
};

const source = (key: "shellSource" | "interpreterSource" | "rendererSource" | "frameJobSource" | "winitSource") => readModuleTreeSource(join(engineRoot, laws[key]));

describe("wgpu retained document owner move", () => {
  it("admits the exact original five-axis invocation grant with an independent schema oracle", () => {
    const validate = new Ajv({ strict: true }).compile(grantSchema);
    const ours = laws.workerInvocation.grantCases.map((original) => { try { expect(parseRetainedCloneGrant(original)).toBe(original); return true; } catch { return false; } });
    const independent = laws.workerInvocation.grantCases.map((original) => validate(original));
    expect(ours).toEqual(laws.workerInvocation.expectedGrantAdmissions);
    expect(independent).toEqual(laws.workerInvocation.expectedGrantAdmissions);
  });

  it("retains original asset invocation authority through the canonical producer and receiving ports", () => {
    const renderer = source("rendererSource");
    const producer = sliceModuleTreeSource(join(engineRoot, laws.rendererSource), "impl semio_framework_job::InteractiveJob for RendererAssetDecodeJob", "struct RendererAssetDecodeWake");
    expect(producer).toContain("JobOutcomeView");
    expect(producer).toContain("descriptor.complete(None, None)");
    expect(producer).toContain("fn borrow_outcome");
    expect(renderer).toContain(laws.workerInvocation.nativeType);
    expect(renderer).toContain(laws.workerInvocation.receiptPort);
    expect(renderer).toContain(laws.workerInvocation.ackPort);
    expect(renderer).not.toContain("session.try_step_on_worker()");
    const host = readFileSync(join(engineRoot, laws.workerInvocation.hostSource), "utf8");
    for (const port of laws.workerInvocation.originalHostPorts) expect(host).toContain(port);
  });

  it("the live asset session receives original authority without constructing its own policy or cancellation", () => {
    const renderer = source("rendererSource");
    const session = sliceModuleTreeSource(join(engineRoot, laws.rendererSource), "impl RendererAssetDecodeSession {", "fn renderer_asset_svg_prefix_is_valid");
    for (const forbidden of laws.workerInvocation.forbiddenSessionAuthority) expect(session).not.toContain(forbidden);
    expect(session).toContain("RefusedWorkerSource::pending(job, (cx.operation(), cx.generation()))");
    expect(session).toContain("source.admit_pending(config, &mut self.session, cx)");
    expect(session).toContain("progress.fits(issued)");
    expect(session).toContain("acknowledge_checked_out_outcome(cx)");
  });

  it("the actual frame receiving owner preserves admission and paid acknowledgement ports", () => {
    const frame = source("frameJobSource");
    expect(frame).toContain(laws.frameReceiving.admissionPort);
    expect(frame).toContain(laws.frameReceiving.receiptPort);
    expect(frame).toContain(laws.frameReceiving.acknowledgementPort);
    expect(frame).not.toContain(laws.frameReceiving.forbiddenOutcomeRemoval);
    expect(frame).not.toContain(laws.frameReceiving.forbiddenAdmission);
  });

  it("keeps the fixture's own alias arithmetic self-consistent", () => {
    expect(fixture.aliasReads.admitted + fixture.publishedAliases).toBe(fixture.aliasCapacity);
    expect(fixture.aliasReads.refusedAt).toBe(fixture.aliasReads.admitted + 1);
    expect(fixture.ownerMove.refusals).toBe(0);
    expect(fixture.ownerMove.reads).toBeGreaterThan(fixture.aliasCapacity);
  });

  it("reads a window body by moving the exact owner, never by minting an alias", () => {
    const shell = source("shellSource");
    for (const reader of laws.documentReaders) expect(shell, `shell must read a document through ${reader}`).toContain(reader);
    for (const walk of laws.terminalCursorWalks) {
      const start = shell.indexOf(`fn ${walk}(`);
      expect(start).toBeGreaterThan(0);
      const boundary = /\n(?:    (?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn |\})/gu;
      boundary.lastIndex = start + 1;
      const end = boundary.exec(shell)?.index ?? shell.length;
      expect(shell.slice(start, end), `${walk} must not alias a document lease`).not.toContain(laws.forbiddenDocumentReader);
    }
  });

  it("releases the chrome step for a terminal document cursor and holds it for every other phase", () => {
    const shell = source("shellSource");
    const phases = Object.entries(fixture.terminalCursor).filter(([phase]) => !phase.startsWith("$"));
    const holders = phases.filter(([, verdict]) => verdict === "hold").map(([phase]) => phase);
    const release = `${laws.terminalCursorRelease}()`;
    const helper = `${laws.terminalCursorReleaseHelper}(`;
    const helperStart = shell.indexOf(`fn ${helper}`);
    expect(helperStart, "the shared opportunity helper exists").toBeGreaterThan(0);
    const helperBody = shell.slice(helperStart, shell.indexOf("\n}", helperStart));
    expect(helperBody).toContain(`!cursor.document.${release}`);
    expect(helperBody).toContain("cursor.document.last_step_was_own_work()");
    expect(helperBody).toContain("cursor.scalar < budget");
    let walkReleases = 0;
    for (const walk of laws.terminalCursorWalks) {
      const start = shell.indexOf(`fn ${walk}(`);
      expect(start, `the ${walk} chrome walk exists`).toBeGreaterThan(0);
      const boundary = /\n(?:    (?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn |\})/gu;
      boundary.lastIndex = start + 1;
      const end = boundary.exec(shell)?.index ?? -1;
      const body = shell.slice(start, end < 0 ? undefined : end);
      expect(body.includes(release) || body.includes(helper), `the ${walk} chrome walk releases a terminal cursor directly or through the bounded opportunity helper`).toBe(true);
      walkReleases += body.split(release).length - 1;
    }
    expect(shell.split(release).length - 1, "every terminal-cursor release sits in a named chrome walk or its shared opportunity helper").toBe(walkReleases + helperBody.split(release).length - 1);
    expect(holders.length).toBe(phases.length - 2);
    const interpreter = source("interpreterSource");
    for (const phase of holders) expect(interpreter, `the cursor must still have a ${phase} phase to hold on`).toContain(`UiDocumentFramePhase::${phase[0]!.toUpperCase()}${phase.slice(1)}`);
  });

  it("retries every refusable ingress fault and only faults on the terminal ones", () => {
    const interpreter = source("interpreterSource");
    for (const row of fixture.ingressRefusals) {
      const named = interpreter.includes(`UiDocumentIngressFault::${row.fault}`);
      expect(named, `${row.fault} must be classified explicitly, not by a catch-all`).toBe(!row.terminal);
    }
  });

  it("treats a superseded frame opportunity as a rebuild, not as a recorded renderer fault", () => {
    const renderer = source("rendererSource");
    const superseded = [...renderer.matchAll(new RegExp(`AppFrameTransactionStep::${laws.supersededVariant}`, "gu"))];
    expect(superseded.length, "the variant plus one answer per guard").toBeGreaterThanOrEqual(3);
    expect(fixture.frameOpportunity.every((row) => row.verdict === "superseded"), "every freshness condition is a rebuild, not a fault").toBe(true);
    const opening = "context.set_stage(self.stage_label());", closing = "self.base_witness = Some(current_witness);";
    const guard = sliceModuleTreeSource(join(engineRoot, laws.rendererSource), opening, closing);
    expect(guard, "the freshness guard opens the transaction step").toContain(opening);
    expect(guard, "the freshness guard closes on the base witness it adopts").not.toBe(sliceModuleTreeSource(join(engineRoot, laws.rendererSource), opening));
    expect(guard, "no freshness condition may record a renderer fault").not.toContain(laws.supersededFaultRecorder);
    expect(source("frameJobSource")).toContain(`AppFrameTransactionStep::${laws.supersededVariant}`);
  });

  it("charges the effect-storm budget once per flush round", () => {
    const renderer = source("rendererSource");
    expect(fixture.effectStorm.chargedPer).toBe("round");
    expect(renderer).toContain(`const EFFECT_STORM_BUDGET: u32 = ${fixture.effectStorm.budget};`);
    const roundStart = renderer.indexOf("fn begin_effect_round(");
    expect(roundStart).toBeGreaterThan(0);
    const round = renderer.slice(roundStart, renderer.indexOf("\n    }", roundStart));
    expect(round).toMatch(/self\.effect_opportunities = next;\s+self\.stage = FrameTransactionStage::FlushEffects;/u);
    expect(renderer.split(laws.effectStormChargeSite)).toHaveLength(2);
    expect(renderer.match(/self\.begin_effect_round\(runtime\)/gu)).toHaveLength(2);
    expect(renderer).toMatch(/Ok\(FrameInputActionStep::Blocked\) => \{\s+return self\.begin_effect_round\(runtime\);/u);
  });

  it("bounds the browser present loop by a share of the ratified ceiling and the frame build by one Worker turn", () => {
    const frameJob = source("frameJobSource");
    expect(source("winitSource"), `the present deadline must name ${laws.presentDriveBudget}`).toContain(`semio_framework_job::${laws.presentDriveBudget}`);
    expect(frameJob, "the frame build advances one retained Worker turn per scheduler callback").toContain(laws.frameWorkerTurn);
    expect(frameJob, "the frame build runs no caller-side drive loop").not.toContain(laws.forbiddenFrameDriveLoop);
  });
});
