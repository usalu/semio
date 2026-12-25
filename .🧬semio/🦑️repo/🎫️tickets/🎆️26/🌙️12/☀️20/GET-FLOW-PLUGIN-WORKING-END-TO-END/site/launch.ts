/** 🚀️ Runs one repository script as a child of a fresh root invocation of the site's playground: `repo launch.ts <workspace> <script> <args...>`, the variant is `$SITE_VARIANT` (default `flow`). */
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspaceArgument, scriptArgument, ...args] = process.argv.slice(2);
if (!workspaceArgument || !scriptArgument) throw Error("usage: repo launch.ts <workspace> <script> <args...>");
const workspace = resolve(workspaceArgument), script = resolve(workspace, scriptArgument), variant = process.env.SITE_VARIANT ?? "flow";
const load = (path: string) => import(pathToFileURL(join(workspace, path)).href);
const { runWorkspaceScriptMain } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");
const { issueRepositoryScriptProvidersV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts");
const { rootCommandFreshCapabilitiesV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts");
const { BundleScript, ScriptRouter } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { scriptInvocationEnvironment } = await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts");
const { runOwnedCommand } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
issueRepositoryScriptProvidersV1(process.env);

const catalog = process.env.SITE_PLUGIN_CATALOG ? { SEMIO_PLUGIN_CATALOG: process.env.SITE_PLUGIN_CATALOG } : {};

class LaunchScript extends BundleScript {
  async run(): Promise<void> {
    await runOwnedCommand(process.execPath, [script, ...args], workspace, "site:launch", 0, { env: scriptInvocationEnvironment(this.invocation, { ...process.env, ...catalog }), signal: this.invocation.control.signal });
  }
}

await runWorkspaceScriptMain(new ScriptRouter(workspace).register("launch", LaunchScript), { argv: ["launch"], freshCapabilities: async () => ({ ...(await rootCommandFreshCapabilitiesV1(workspace, ["dev", "playground", variant, "react", "release"], process.env)), codeRoot: workspace }) });
