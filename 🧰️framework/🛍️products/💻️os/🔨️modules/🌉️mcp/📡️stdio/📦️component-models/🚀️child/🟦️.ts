import { readFileSync } from "node:fs";
import { join } from "node:path";
import { runtimeParseTomlV1 } from "../../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";
import { readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { mcpBuildChildEnvironmentV1 } from "../../🎟️capacity/🟦️.ts";
import { runMcpRepoChildV1 } from "../../../📦️binary/🟦️.ts";
import diagnostics from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎯️ The plugin crate target that builds and publishes its MCP model. */
export const MCP_COMPONENT_TARGET_V1 = "component-model";

/** 🏷️ The build project of the plugin crate at `cratePath`: the name its Cargo package declares. */
export function mcpComponentProjectV1(repoRoot: string, cratePath: string): string {
  const name = (runtimeParseTomlV1(readFileSync(join(repoRoot, cratePath, "Cargo.toml"), "utf8")) as { package?: { name?: unknown } }).package?.name;
  if (typeof name !== "string" || !name) throw Error(`Cargo package name required: ${cratePath}`);
  return name;
}

function boundedDiagnosticV1(line:string):string {
  const {maximumLineBytes,truncationMarker}=diagnostics.const;
  if(Buffer.byteLength(line,"utf8")<=maximumLineBytes)return line;
  const limit=maximumLineBytes-Buffer.byteLength(truncationMarker,"utf8");let prefix="",bytes=0;
  for(const point of line){const size=Buffer.byteLength(point,"utf8");if(bytes+size>limit)break;prefix+=point;bytes+=size;}
  return prefix+truncationMarker;
}

/** 🗿️ Builds and publishes the component model of one plugin in a fresh `repo run <project>:component-model:<mode>` child with the launcher's exact build mode. The child's output reports progress and the abort signal stops it. The child obtains its own capacity grant and failures retain its last progress lines.
 * @see ../../../../🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts */
export async function buildMcpComponentModelV1(repoRoot: string, missing: Readonly<{ pluginId: string; cratePath: string }>, mode: string, progress: (line: string) => void, signal: AbortSignal, environment: NodeJS.ProcessEnv = process.env, run: typeof runMcpRepoChildV1 = runMcpRepoChildV1): Promise<void> {
  signal.throwIfAborted();
  const target = `${mcpComponentProjectV1(repoRoot, missing.cratePath)}:${MCP_COMPONENT_TARGET_V1}:${readBuildMode(mode)}`, tail: string[] = [];
  progress(`[semio-os-mcp] building the component model of plugin ${missing.pluginId} via repo run ${target}`);
  const status = await run(repoRoot, ["run", target, "--output=stream"], line => { const bounded=boundedDiagnosticV1(line); tail.push(bounded); if (tail.length > diagnostics.const.retainedLines) tail.shift(); progress(bounded); }, signal, mcpBuildChildEnvironmentV1(environment));
  signal.throwIfAborted();
  if (status !== 0) throw Error(`component model build of plugin ${missing.pluginId} exited with status ${status}${tail.length ? `: ${tail.join(" | ")}` : ""}`);
}
