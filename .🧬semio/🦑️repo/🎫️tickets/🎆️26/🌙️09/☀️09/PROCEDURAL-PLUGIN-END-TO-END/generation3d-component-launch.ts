#!/usr/bin/env repo
import { join } from "node:path";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🏁️main/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { repositoryCargoNetworkV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { descriptorEmitterPinArgumentsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";

/** 📌️ Requires the canonical prototype published-emitter identity. */
export function generation3dPin(args: readonly string[], mode: unknown, platform: unknown) {
  if (args.length !== 2 || args[0] !== "--published-emitter" || !args[1]) throw Error("generation3d --published-emitter <binarySha256:receiptSha256:indexSha256>");
  return descriptorEmitterPinArgumentsV1(args[1], mode, platform);
}

/** 🎛️ Parses the optional retained checkout only for a serial closure. */
export function generation3dArguments(args: readonly string[]): { serial: boolean; digest?: string; pin: readonly string[] } {
  const serial = args[0] === "--serial-closure", rest = serial ? args.slice(1) : args;
  if (rest[0] !== "--retained-snapshot") return { serial, pin: rest };
  if (!serial || !/^[0-9a-f]{64}$/u.test(rest[1] ?? "")) throw Error("A serial retained snapshot requires an exact lowercase SHA-256 digest");
  return { serial, digest: rest[1], pin: rest.slice(2) };
}

/** 🎚️ Requires the serial driver mode supported with a parent memory grant. */
export function generation3dRequireSerialEnvironment(mode: string | undefined, jobs: string | undefined): void {
  if ((mode !== "finals" && mode !== "never") || jobs !== "1") throw Error("Serial closure requires SEMIO_OFFLOAD=finals or never and CARGO_BUILD_JOBS=1");
}

/** ⚖️ Requires the retained checkout to describe the entire current owner plan. */
export function generation3dRequireSnapshotPlan(live: unknown, retained: unknown): void {
  if (JSON.stringify(live) !== JSON.stringify(retained)) throw Error("Retained snapshot component plan differs from the live full plan");
}

type SerialPlan = { passes: readonly { id: string; manifest: string; packages: readonly { name: string; manifest: string }[] }[]; jobs?: readonly unknown[]; stageAfter?: Readonly<Record<string, readonly unknown[]>> };
type SerialWorkspace = { manifest: string; pluginIds: Readonly<Record<string, string>> };

/** 🧭️ Requires exact singleton projections of the full owner plan in its original order. */
export function generation3dSerialOwners(full: SerialPlan, workspaces: readonly SerialWorkspace[], selected: ReadonlySet<string>, plan: (id: string) => SerialPlan): string[] {
  const simple = (value: SerialPlan) => (value.jobs?.length ?? 0) === 0 && Object.values(value.stageAfter ?? {}).every(rows => rows.length === 0);
  if (!simple(full) || !selected.size) throw Error("Serial closure requires a nonempty independent owner plan");
  const owners: string[] = [];
  for (const pass of full.passes) for (const pkg of pass.packages) {
    const matches = workspaces.filter(row => row.manifest === pass.manifest && row.pluginIds[pkg.name]);
    if (matches.length !== 1) throw Error("Serial owner mapping is ambiguous");
    const id = matches[0]!.pluginIds[pkg.name]!;
    if (!selected.has(id) || owners.includes(id)) throw Error("Serial closure owner coverage mismatch");
    const one = plan(id);
    if (!simple(one) || one.passes.length !== 1 || JSON.stringify(one.passes[0]) !== JSON.stringify({ ...pass, packages: [pkg] })) throw Error(`Serial singleton plan mismatch: ${id}`);
    owners.push(id);
  }
  if (owners.length !== selected.size) throw Error("Serial closure owner coverage mismatch");
  return owners;
}

/** 🧩️ Builds the catalog's complete Generation3d browser closure under the issued caller. */
class Generation3dComponents extends BundleScript {
  async run(args: string[]): Promise<void> {
    const { serial, digest, pin } = generation3dArguments(args);
    const emitterPin = generation3dPin(pin, readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode, process.platform);
    const { buildComponentClosureV1, playgroundComponentClosureV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
    const ids = playgroundComponentClosureV1("generation3d", "full");
    const network = repositoryCargoNetworkV1(this.invocation, this.repoRoot);
    if (!serial) {
      const control = scriptCompilerAdmissionControlV1(this.invocation, "component:driver", 0);
      const outcome = await buildComponentClosureV1(this.repoRoot, ids, { facet: "browser", invocation: this.invocation, network, control, freshLane: false, snapshotSources: true, emitterPin });
      console.log(`[generation3d components] built, described and materialized; report ${outcome.report}`);
      return;
    }
    generation3dRequireSerialEnvironment(process.env.SEMIO_OFFLOAD, process.env.CARGO_BUILD_JOBS);
    const mode = readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode;
    const { componentPassPlanV1, componentWorkspacesV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "component:driver", 0);
    const workspaces = componentWorkspacesV1(this.repoRoot), plan = componentPassPlanV1(this.repoRoot, ids, mode, workspaces), fullPlan = JSON.stringify(plan);
    const owners = generation3dSerialOwners(plan, workspaces, ids, id => componentPassPlanV1(this.repoRoot, new Set([id]), mode, workspaces));
    const requirePlan = () => { if (JSON.stringify(componentPassPlanV1(this.repoRoot, ids, mode)) !== fullPlan) throw Error("Serial closure plan changed during execution"); };
    requirePlan();
    const { captureCheckoutSnapshotV1, checkoutSnapshotBaseV1, checkoutSnapshotIdV1, checkoutSnapshotOfV1, holdCheckoutSnapshotV1, requireCheckoutSnapshotRootV1 } = await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
    let snapshot: { root: string; digest: string };
    if (digest !== undefined) {
      const id = checkoutSnapshotIdV1(digest), root = join(checkoutSnapshotBaseV1(this.repoRoot), id);
      if (!checkoutSnapshotOfV1(root, this.repoRoot)) throw Error("Retained snapshot must be a managed checkout");
      await holdCheckoutSnapshotV1(this.repoRoot, id);
      const receipt = await requireCheckoutSnapshotRootV1(root, this.repoRoot);
      if (receipt.digest !== digest) throw Error("Retained snapshot digest does not match the requested digest");
      const { componentSnapshotPlanV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts");
      generation3dRequireSnapshotPlan(plan, componentSnapshotPlanV1(this.repoRoot, root, ids, mode));
      requirePlan();
      snapshot = { root, digest };
      console.log(`[snapshot] retained source root ${root} digest ${digest}`);
    } else {
      const { prepareComponentCutCandidatesV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
      await prepareComponentCutCandidatesV1(this.repoRoot, ids, this.invocation, control);
      snapshot = await captureCheckoutSnapshotV1({ workspace: this.repoRoot, signal: control.signal, onEvent: text => console.log(`[snapshot] ${text}`) });
    }
    for (const id of owners) {
      requirePlan();
      const outcome = await buildComponentClosureV1(this.repoRoot, new Set([id]), { facet: "browser", invocation: this.invocation, network, control, freshLane: false, snapshotSources: snapshot.root, serialCompilerGrowth: true, emitterPin });
      console.log(`[generation3d components] ${id} report ${outcome.report}`);
    }
    const { builtPluginModulesRootIn, preparedComponentVerdict } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts");
    const { stagedComponentFacts } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
    for (const id of owners) {
      const facts = stagedComponentFacts(builtPluginModulesRootIn(this.repoRoot, mode), id, this.repoRoot);
      const verdict = preparedComponentVerdict(facts, { SEMIO_DEV_STALE_COMPONENT_POLICY: "refuse" });
      if (facts.sourceVerdict?.kind !== "current" || verdict.kind !== "prepared") throw Error(`Serial closure final live verification failed: ${id} ${verdict.kind}`);
    }
    requirePlan();
    if (JSON.stringify([...playgroundComponentClosureV1("generation3d", "full")].sort()) !== JSON.stringify([...ids].sort())) throw Error("Serial closure selection changed during execution");
    console.log(`[generation3d components] ${owners.length} owners staged and current; snapshot ${snapshot.digest}`);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("generation3d", Generation3dComponents);
if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
