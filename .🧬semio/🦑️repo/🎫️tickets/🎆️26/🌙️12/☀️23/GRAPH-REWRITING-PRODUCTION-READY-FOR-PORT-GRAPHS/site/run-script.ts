/** 🚪️ Runs one owner script of the frozen copy as the installed launcher would: `bun run-script.ts <folder> <script> [segments…]`. The launcher serves only the live checkout. */
import { join, resolve } from "node:path";

const copy = process.env.SEMIO_WORKSPACE_ROOT!, [folder, script, ...segments] = process.argv.slice(2);
if (!copy || !folder || !script) throw new Error("run-script.ts <folder> <script> [segments…] with SEMIO_WORKSPACE_ROOT set");
const load = (path: string) => import(join(copy, "🧰️framework", path));
const { ScriptRouter, BundleScript, scriptInvocationEnvironment } = await load("🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { runOwnedCommand } = await load("🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
const { runWorkspaceScriptMain } = await load("🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");

class ForwardScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runOwnedCommand(process.execPath, [resolve(copy, folder!, script!), ...args], resolve(copy, folder!), "site:script", 6 * 60 * 60 * 1000, { env: scriptInvocationEnvironment(this.invocation, process.env) });
  }
}

await runWorkspaceScriptMain(new ScriptRouter(copy, copy).register("forward", ForwardScript), { argv: ["forward", ...segments] });
