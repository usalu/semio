/** 🕸️ Runs the playground's renderer engine wasm producers (real source admission with the real limits, real build, real surface browser test) from a sealed
 * checkout snapshot without reading the live project graph.
 * usage: SEMIO_RUN_SOURCE=<run source of the snapshot> repo tools exec --light bun -- <this file> proof <owner-folder>... */
import {join, resolve} from "node:path";
import {BundleScript, ScriptRouter} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runWorkspaceScriptMain} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts";
import {issueRepositoryScriptProvidersV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import {rootCommandFreshCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts";

const repo = resolve(import.meta.dirname, "../../../../../../..");
class ProofScript extends BundleScript {
  async run(owners: string[]): Promise<void> {
    for (const owner of owners) {
      const root = join(JSON.parse(process.env.SEMIO_RUN_SOURCE!).root, owner, "📦️packages/🦀️rust");
      console.log(`[proof] ${owner} start ${new Date().toTimeString().slice(0, 8)}`);
      const {WasmScript} = await import(join(repo, owner, "📦️packages/🦀️rust/📜️script.ts"));
      await new WasmScript(root, repo, this.invocation).run([]);
      console.log(`[proof] ${owner} ok ${new Date().toTimeString().slice(0, 8)}`);
    }
  }
}
issueRepositoryScriptProvidersV1(process.env);
process.env.SEMIO_BUILD_MODE = "prototype";
await runWorkspaceScriptMain(new ScriptRouter(repo).register("proof", ProofScript), {argv: ["proof", ...process.argv.slice(2)], freshCapabilities: async () => ({...await rootCommandFreshCapabilitiesV1(repo, ["dev", "playground", "bim", "react", "prototype"], process.env), codeRoot: repo})});
