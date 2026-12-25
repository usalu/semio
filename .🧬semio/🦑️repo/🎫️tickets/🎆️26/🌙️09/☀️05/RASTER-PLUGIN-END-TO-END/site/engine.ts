/** 🕸️ Runs one renderer engine owner's `wasm` command under a fresh root invocation: repo engine.ts <workspace> <engine owner directory> */
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [workspaceArgument, ownerArgument] = process.argv.slice(2);
if (!workspaceArgument || !ownerArgument) throw Error("usage: repo engine.ts <workspace> <engine owner directory>");
const workspace = resolve(workspaceArgument), owner = resolve(workspace, ownerArgument);
const load = (path: string) => import(pathToFileURL(join(workspace, path)).href);
const { runWorkspaceScriptMain } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts");
const { issueRepositoryScriptProvidersV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts");
issueRepositoryScriptProvidersV1(process.env);
const { rootCommandFreshCapabilitiesV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts");
const { ScriptRouter } = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { WasmScript } = await import(pathToFileURL(join(owner, "📜️script.ts")).href);
await runWorkspaceScriptMain(new ScriptRouter(owner).register("wasm", WasmScript), { argv: ["wasm"], freshCapabilities: async () => ({ ...(await rootCommandFreshCapabilitiesV1(workspace, ["dev", "playground", "raster", "react", "release"], process.env)), codeRoot: workspace }) });
