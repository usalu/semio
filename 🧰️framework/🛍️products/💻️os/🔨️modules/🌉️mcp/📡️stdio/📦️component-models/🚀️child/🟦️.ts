import { readFileSync } from "node:fs";
import { join } from "node:path";
import { runtimeParseTomlV1 } from "../../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";
import { readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { mcpBuildChildEnvironmentV1 } from "../../🎟️capacity/🟦️.ts";
import { runMcpRepoChildV1 } from "../../../📦️binary/🟦️.ts";

/** 🎯️ The build target every plugin crate owns that builds and publishes its component: its module and its model. */
export const MCP_COMPONENT_TARGET_V1 = "component";

/** 🏷️ The build project of the plugin crate at `cratePath`: the name its Cargo package declares. */
export function mcpComponentProjectV1(repoRoot: string, cratePath: string): string {
  const name = (runtimeParseTomlV1(readFileSync(join(repoRoot, cratePath, "Cargo.toml"), "utf8")) as { package?: { name?: unknown } }).package?.name;
  if (typeof name !== "string" || !name) throw Error(`Cargo package name required: ${cratePath}`);
  return name;
}

/** 🗿️ Builds and publishes the component model of one plugin in a fresh `repo run <project>:component:<mode>` child that builds in exactly the `mode` of the launcher, never a default, so every build reads the current Sources and policies and a long-lived launcher never needs a restart; the child's output is the progress, `signal` stops it, the child holds its own growable capacity grant like any `repo run` (the grant variables of `environment` are removed, never handed down), and a failure rejects with the child's last lines.
 * @see ../../../../🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts */
export async function buildMcpComponentModelV1(repoRoot: string, missing: Readonly<{ pluginId: string; cratePath: string }>, mode: string, progress: (line: string) => void, signal: AbortSignal, environment: NodeJS.ProcessEnv = process.env, run: typeof runMcpRepoChildV1 = runMcpRepoChildV1): Promise<void> {
  signal.throwIfAborted();
  const target = `${mcpComponentProjectV1(repoRoot, missing.cratePath)}:${MCP_COMPONENT_TARGET_V1}:${readBuildMode(mode)}`, tail: string[] = [];
  progress(`[semio-os-mcp] building the component model of plugin ${missing.pluginId} via repo run ${target}`);
  const status = await run(repoRoot, ["run", target, "--output=stream"], line => { tail.push(line); if (tail.length > 8) tail.shift(); progress(line); }, signal, mcpBuildChildEnvironmentV1(environment));
  signal.throwIfAborted();
  if (status !== 0) throw Error(`component model build of plugin ${missing.pluginId} exited with status ${status}${tail.length ? `: ${tail.join(" | ")}` : ""}`);
}
