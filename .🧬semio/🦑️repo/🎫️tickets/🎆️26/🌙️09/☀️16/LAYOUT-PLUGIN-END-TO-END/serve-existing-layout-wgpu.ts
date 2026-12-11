#!/usr/bin/env repo
/** 🧊️ Serves the activated Layout WGPU publication for browser verification. */
import { ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
import { ServeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/📜️script.ts";

const root = findWorkspaceRoot(import.meta.dirname);
const args = ["layout", "prototype", "--port", process.env.S_OS_PORT ?? "6179", "--host", "127.0.0.1",
  "--composition", "✏️s/🧑‍💻dev/🧩️catalog/🧊️wgpu/🟦️.ts"];
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(root, root).register("serve", ServeScript), {
  argv: ["serve", ...args],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "@semio-tech/framework-os-dev:serve-layout-wgpu-prototype"], process.env),
});
