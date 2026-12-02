#!/usr/bin/env repo
import { join, resolve } from "node:path";
import { repositoryCargoNetworkV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { componentPassPlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { buildComponentClosureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
import { descriptorEmitterPinArgumentsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { passHistoryProfileV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { componentFleetChargeV1, componentPassPeakMegabytesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts";
import { readUnitHistoryV1, unitHistoryPathV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";

/** 🧩️ Publishes selected Norm components in the same owned Hub workspace pass. */
class NormComponentClosure extends BundleScript {
  async run(args: string[]): Promise<void> {
    const selected = new Set(args);
    const allowed = new Set(["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"]);
    if (!selected.size || selected.size !== args.length || args.some(id => !allowed.has(id))) {
      throw Error("Pass one or more distinct Norm plugin IDs");
    }
    const pin = process.env.NORM_DESCRIPTOR_EMITTER_PIN;
    const emitterPin = pin === undefined ? undefined : descriptorEmitterPinArgumentsV1(pin, "prototype", process.platform);
    const outcome = await buildComponentClosureV1(this.repoRoot, selected, {
      facet: "browser",
      invocation: this.invocation,
      network: repositoryCargoNetworkV1(this.invocation, this.repoRoot),
      control: scriptCompilerAdmissionControlV1(this.invocation, "component:driver", 0),
      serialCompilerGrowth: true,
      ...(emitterPin === undefined ? {} : { emitterPin }),
      ...(process.env.NORM_FROZEN_COMPONENT_BUILD === "1" ? { snapshotSources: process.env.NORM_RETAINED_COMPONENT_SNAPSHOT ?? true as const } : {}),
    });
    console.log(`[component] ${args.join(", ")}: built, described and materialized; report ${outcome.report}`);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("component", NormComponentClosure);
if (import.meta.main) {
  const [command, ...args] = process.argv.slice(2);
  if (command === "plan") {
    const root = resolve(import.meta.dirname, "../../../../../../..");
    const plan = componentPassPlanV1(root, new Set(args), "prototype");
    const history = await readUnitHistoryV1(unitHistoryPathV1(join(repositoryCachePartitionRootDataV1(root, "rust"), "components")));
    const estimates = plan.passes.map(pass => {
      const profile = passHistoryProfileV1(root, pass);
      const compilerMiB = componentPassPeakMegabytesV1(history, { ...pass, profile }, 1);
      return { pass: pass.id, profile, compilerMiB, passOverheadMiB: componentFleetChargeV1.footprintMegabytes };
    });
    console.log(JSON.stringify({ ...plan, estimates }));
  } else {
    await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
  }
}
