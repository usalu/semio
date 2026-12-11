#!/usr/bin/env repo
/** 🧵️ Runs the owned JS-only WGPU frame-worker generator under a fresh repository invocation. */
import { resolve } from "node:path";
import { BundleScript, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { BuildScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📜️script.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
const root = findWorkspaceRoot(import.meta.dirname);

issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust"), root).register("build", BuildScript), { argv: ["build", "prototype"], freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "@semio-tech/framework-renderer-wgpu:wasm:prototype"], process.env) });
