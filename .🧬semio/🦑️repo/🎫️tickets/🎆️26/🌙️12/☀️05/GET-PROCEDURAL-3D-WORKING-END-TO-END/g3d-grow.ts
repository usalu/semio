#!/usr/bin/env repo
/** 📈️ Grows the elastic products image in place under an issued control (the headroom gate that no opening path calls today). */
import { resolve } from "node:path";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { growElasticImageForHeadroomV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📈️headroom/🟦️.ts";
class GrowScript extends BundleScript {
  async run(): Promise<void> {
    const control = scriptCompilerAdmissionControlV1(this.invocation, "g3d:grow", 0);
    await growElasticImageForHeadroomV1(this.repoRoot, control, "products", { requiredBytes: 8 * 2 ** 30, availableBytes: 109 * 2 ** 20 });
    console.log("grown");
  }
}
await receiveScriptProcessInvocation(process.env, original => runScriptMain(new ScriptRouter(import.meta.dirname).register("grow", GrowScript), { invocation: original, defaultCommand: "grow" }));
