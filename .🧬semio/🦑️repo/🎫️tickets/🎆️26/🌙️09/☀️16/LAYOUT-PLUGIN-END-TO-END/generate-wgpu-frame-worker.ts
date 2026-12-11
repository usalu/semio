#!/usr/bin/env repo
/** 🧵️ Runs the owned JS-only WGPU frame-worker generator under a fresh repository invocation. */
import { resolve } from "node:path";
import { BundleScript, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { generateFrameWorker } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
const root = findWorkspaceRoot(import.meta.dirname);
class Generate extends BundleScript {
  async run(): Promise<void> { await generateFrameWorker(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript")); }
}
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(root, root).register("generate", Generate), { argv: ["generate"], freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "@semio-tech/framework-renderer-wgpu:generate-frame-worker"], process.env) });
