#!/usr/bin/env repo
/** 📦️ Activates the published Layout React component for browser verification. */
import { ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { ActivationScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🏃️execution/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
const root = findWorkspaceRoot(import.meta.dirname);
const args = ["layout", "react", "prototype"];
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(root, root).register("activate", ActivationScript), {
  argv: ["activate", ...args],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "@semio-tech/framework-os-dev:activate-layout-react-prototype"], process.env),
});
