#!/usr/bin/env repo
/** 🌐️ Serves the existing Process3D React publication for browser diagnostics. */
import { BundleScript, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { ServeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";
import { join } from "node:path";

const root = findWorkspaceRoot(import.meta.dirname);
class ExistingServe extends BundleScript {
  async run(args: string[]): Promise<void> {
    await new ServeScript(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"), root, this.invocation).runExisting(args);
  }
}
const args = ["process3d", "react", "prototype"];
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(new ScriptRouter(root, root).register("serve", ExistingServe), {
  argv: ["serve", ...args],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "@semio-tech/framework-os-dev:serve-process3d-react-prototype"], process.env),
});
