/** 🚀️ Runs one repository script as a child of a fresh root invocation: repo launch.ts <workspace> <script> <args...>
 * The caller capabilities are the plain ones of a release bundle: no playground preparation stage runs, a bundle over staged artifacts starts none of its generators.
 * The bundling script itself asks the host memory queue for `VITE_ENTRY_MEGABYTES`, its measured peak. */
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspaceArgument, scriptArgument, ...args] = process.argv.slice(2);
if (!workspaceArgument || !scriptArgument) throw Error("usage: repo launch.ts <workspace> <script> <args...>");
const workspace = resolve(workspaceArgument), script = resolve(workspace, scriptArgument);
const load = (path: string) => import(pathToFileURL(join(workspace, path)).href);
const { runWorkspaceScriptMain } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");
const { issueRepositoryScriptProvidersV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts");
const { createNativeBuildCallerCapabilitiesV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts");
const { parseBuildInvocationV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts");
const { withRootCommandCapacityV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts");
const { ownGrantEnvironmentV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts");
const { BundleScript, ScriptRouter } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { scriptInvocationEnvironment } = await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts");
const { runOwnedCommand } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
issueRepositoryScriptProvidersV1(process.env);

const catalog = process.env.SITE_PLUGIN_CATALOG ? { SEMIO_PLUGIN_CATALOG: process.env.SITE_PLUGIN_CATALOG } : {};

/** 📏️ Declared to the queue: the bundling process tree peaked at 2,442 MB on 2026-12-25 (2,365 modules, 53 s); other admitted stages can supply their own measured reservation. */
const requested = process.env.SEMIO_RASTER_SITE_TASK_MEGABYTES;
const memoryMegabytes = requested === undefined ? 2560 : Number(requested);
if (!Number.isSafeInteger(memoryMegabytes) || memoryMegabytes < 512) throw new Error("Specify a valid release task memory reservation");

class LaunchScript extends BundleScript {
  async run(): Promise<void> {
    const bundle = (admitted: Readonly<Record<string, string>>) => runOwnedCommand(process.execPath, [script, ...args], workspace, "site:launch", 0, { env: { ...scriptInvocationEnvironment(this.invocation, { ...process.env, ...catalog }), ...admitted }, signal: this.invocation.control.signal });
    await withRootCommandCapacityV1("site:launch", bundle, { megabytes: memoryMegabytes, environment: ownGrantEnvironmentV1(process.env), signal: this.invocation.control.signal });
  }
}

await runWorkspaceScriptMain(new ScriptRouter(workspace).register("launch", LaunchScript), { argv: ["launch"], freshCapabilities: async () => ({ ...createNativeBuildCallerCapabilitiesV1(workspace, ["dev", "playground", "raster", "react", "release"], parseBuildInvocationV1([], process.env).tool, process.env), codeRoot: workspace }) });
