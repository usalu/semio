
import { receiveScriptProcessInvocation } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readBuildMode } from "../../../🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { publishCanvasRuntimeAssetsV1 } from "../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-assets/🟦️.ts";
import { runTestScript } from "../../🧪️tests/🔬️rust-package-commands/🟦️.ts";
/** 🖼️ Executes every General Canvas owning package target: the producer crates bottom up, then the facade. */
class TestScript extends BundleScript {
  async run(segments:string[]): Promise<void> {
    await runTestScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, segments);
  }
}
/** 📦️ Stages the runtime asset directories (compiler fonts, label face, icon pack) as provenance-marked trees every production and play bundle copies, and the guest subset the package asset route serves. */
class StageRuntimeAssetsScript extends BundleScript {
 async run(segments:string[]):Promise<void>{
  if(segments.length)throw new Error("stage-runtime-assets takes no arguments");
  await publishCanvasRuntimeAssetsV1(this.repoRoot, this.invocation, readBuildMode(process.env.SEMIO_BUILD_MODE));
 }
}
await receiveScriptProcessInvocation(process.env, original => runScriptMain(new ScriptRouter(import.meta.dirname).register("test",TestScript).register("stage-runtime-assets",StageRuntimeAssetsScript), { invocation: original, defaultCommand: "test" }));
