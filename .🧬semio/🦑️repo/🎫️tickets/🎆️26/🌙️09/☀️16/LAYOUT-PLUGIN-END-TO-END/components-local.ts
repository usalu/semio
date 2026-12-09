#!/usr/bin/env repo
/** 🧰️ Runs the owned component driver under a fresh workspace invocation. */
import { ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { ComponentsScript } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";

const root = findWorkspaceRoot(import.meta.dirname);
const args = process.argv.slice(2);
const router = new ScriptRouter(root, root).register("components", ComponentsScript);
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(router, {
  argv: ["components", ...args],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "workspace:components", "--", ...args], process.env),
});
