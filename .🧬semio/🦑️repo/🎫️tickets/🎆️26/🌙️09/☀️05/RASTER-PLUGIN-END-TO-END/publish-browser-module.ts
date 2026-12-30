#!/usr/bin/env repo
/** 📤️ Publishes the browser module of an already published component model: transpile (stage cache), optimize (honours `SEMIO_WASM_OPT`), bridge, receipts, probe and publication, without Cargo. argv: <plugin> <crate path> <stage cache folder> <work folder>. */
import { mkdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { BundleScript, ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";

const root = findWorkspaceRoot(import.meta.dirname);

class PublishScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const [pluginId, cratePath, stages, work] = segments;
    if (!pluginId || !cratePath || !stages || !work) throw Error("usage: publish <plugin> <crate path> <stage cache folder> <work folder>");
    const invocation = this.invocation, control = scriptCompilerAdmissionControlV1(invocation, "components:publish", 0);
    const plugin = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
    const { withRepositoryCompilerRuntimeEntriesV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
    const { readNativeCallerAuthorityV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
    const { withComponentModelV1 } = await import(`${plugin}/📦️model/👓️reading/🟦️.ts`);
    const { componentStageTargetV1 } = await import(`${plugin}/🖨️describe/🧩️component-stage/🟦️.ts`);
    const { transpileComponentModulesV1, optimizeComponentCoresV1, publishComponentBrowserV1 } = await import(`${plugin}/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts`);
    const { stageCacheV1 } = await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts");
    const { codeRoot, original } = readNativeCallerAuthorityV1(invocation.capabilities);
    await withRepositoryCompilerRuntimeEntriesV1(codeRoot, invocation, control, () => withComponentModelV1(root, invocation, { version: 1, mode: original.buildMode, pluginId, cratePath }, control, async (model: any) => {
      const directory = resolve(work);
      rmSync(directory, { recursive: true, force: true });
      mkdirSync(directory, { recursive: true });
      const item = { invocation, repoRoot: root, target: componentStageTargetV1(root, join(root, cratePath, "Cargo.toml")), deliverable: Object.freeze({ profile: original.buildMode, directory: dirname(model.component), wasm: model.component, receipt: model.receiptPath }), cache: stageCacheV1(resolve(stages)), work: directory, environment: { ...process.env }, control: model.control };
      console.log("transpile");
      const transpiled = await transpileComponentModulesV1(item);
      console.log("optimize");
      const optimized = await optimizeComponentCoresV1(item, transpiled);
      console.log(`publish optimization=${optimized ? "applied" : "omitted"}`);
      await publishComponentBrowserV1(item, transpiled, optimized, model.receipt, model.sources, (phase: any, body: any) => body(phase));
      console.log("published");
    }));
  }
}

const router = new ScriptRouter(root, root).register("publish", PublishScript);
await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
