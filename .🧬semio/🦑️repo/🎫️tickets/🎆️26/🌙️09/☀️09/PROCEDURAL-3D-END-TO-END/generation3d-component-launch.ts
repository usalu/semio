#!/usr/bin/env repo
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

/** 🧩️ Builds the catalog's complete Generation3d browser closure under the issued caller. */
class Generation3dComponents extends BundleScript {
  async run(args: string[]): Promise<void> {
    const emitterPin = generation3dPin(args, readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode, process.platform);
    const { buildComponentClosureV1, playgroundComponentClosureV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
    const ids = playgroundComponentClosureV1("generation3d", "full");
    const outcome = await buildComponentClosureV1(this.repoRoot, ids, { facet: "browser", invocation: this.invocation, network: repositoryCargoNetworkV1(this.invocation, this.repoRoot), control: scriptCompilerAdmissionControlV1(this.invocation, "component:driver", 0), freshLane: false, emitterPin });
    console.log(`[generation3d components] built, described and materialized; report ${outcome.report}`);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("generation3d", Generation3dComponents);
if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
