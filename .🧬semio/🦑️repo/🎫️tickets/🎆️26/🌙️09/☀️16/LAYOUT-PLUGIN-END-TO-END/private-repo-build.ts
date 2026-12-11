#!/usr/bin/env repo
/** 🧰️ Invokes the repository native build owner with workspace-issued capabilities. */
import { BundleScript, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
import { runBuildScript } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🟦️.ts";

class Build extends BundleScript {
  async run(): Promise<void> { await runBuildScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }); }
}

const root = findWorkspaceRoot(import.meta.dirname);
const router = new ScriptRouter(root, root).register("build", Build);
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(router, {
  argv: ["build"],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "repo-mcp:build"], process.env),
});
