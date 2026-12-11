#!/usr/bin/env repo
/** 📸️ Captures the Layout component run source under the registered compiler owner. */
import { Script, ScriptRouter, findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { retryOnConcurrentEditV1 } from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { captureComponentRunSourceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
import { withRepositoryCompilerRuntimeEntriesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts";

class CaptureLayoutScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length) throw Error("No arguments expected");
    const invocation = this.invocation;
    const control = scriptCompilerAdmissionControlV1(invocation, "components:layout-source", 0);
    const { codeRoot } = readNativeCallerAuthorityV1(invocation.capabilities);
    await withRepositoryCompilerRuntimeEntriesV1(codeRoot, invocation, control, async () => {
      const source = await retryOnConcurrentEditV1("build", () => captureComponentRunSourceV1(this.repoRoot, { invocation, control, pluginIds: new Set(["layout"]), log: line => process.stderr.write(line + "\n") }), { signal: invocation.control.signal });
      process.stdout.write(JSON.stringify({ root: source.root, digest: source.digest }) + "\n");
    });
  }
}
const root = findWorkspaceRoot(import.meta.dirname);
const router = new ScriptRouter(root, root).register("capture-layout", CaptureLayoutScript);
issueRepositoryScriptProvidersV1(process.env);
await runWorkspaceScriptMain(router, {
  argv: ["capture-layout", ...process.argv.slice(2)],
  freshCapabilities: () => createBuildBootstrapCapabilitiesV1(root, ["run", "workspace:components", "--", "describe", "layout", "--profile", "prototype"], process.env),
});
