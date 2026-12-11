#!/usr/bin/env repo
/** 🧰️ Runs the owned browser factory test under repository-issued native capabilities. */
import { BundleScript, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { testClosedBrowserComponentFactory } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏃️execution/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";

const root = findWorkspaceRoot(import.meta.dirname);
const target = "@semio-tech/framework-os-dev:closed-browser-component-factory-check";
const router = new ScriptRouter(root, root).register("factory", class extends BundleScript {
  async run() {
    await testClosedBrowserComponentFactory(this.repoRoot, this.invocation);
  }
});
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(router, {
  argv: ["factory"],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", target], process.env),
});
