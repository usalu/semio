import { join, resolve } from "node:path";
import { readBuildMode } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { runOwnedCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { scriptInvocationEnvironment, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runDeclaredRustBuildV1, withRepositoryPublishedCargoExecutableV1 } from "../../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";

/** 🔌️ Runs the published Rust CLI as an MCP stdio server under the requested client profile. */
export async function runRunScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, segments: string[]): Promise<void> {
  const { repoRoot, invocation } = context;
  const owner = resolve(context.root, "../../../⌨️cli/📦️packages/🦀️rust");
  const mode = readBuildMode(process.env.SEMIO_BUILD_MODE);
  await runDeclaredRustBuildV1(repoRoot, "@semio-tech/repo-cli-rs", owner, invocation, [], "build-cli");
  const control = scriptCompilerAdmissionControlV1(invocation, "cargo:published-execution", 0);
  const binary = process.platform === "win32" ? "repo.exe" : "repo";
  await withRepositoryPublishedCargoExecutableV1(join(owner, "Cargo.toml"), binary, repoRoot, mode, invocation, control, async (artifact, phase) => {
    const environment = scriptInvocationEnvironment(invocation, artifact.environment);
    const profile = segments[0]?.trim();
    await runOwnedCommand(artifact.path, ["mcp"], repoRoot, "repo:mcp", 0, {
      deadline: phase,
      signal: phase.signal,
      env: profile ? { ...environment, SEMIO_REPO_MCP_CLIENT: profile } : environment,
    });
  });
}
