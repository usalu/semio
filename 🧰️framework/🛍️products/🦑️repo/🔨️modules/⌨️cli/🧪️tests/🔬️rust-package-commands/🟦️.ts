import type { ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🧪️ Runs the installed `repo` against the root-scope cases after the crate suites. */
export async function runInstalledScopeTests(repoRoot: string, invocation: ScriptInvocation): Promise<void> {
  await (await import("../../🔌️mcp-verb/📁️root-scope/🧪️installed/🏃️repo-scope-runner/🟦️.ts")).runInstalledRepoScopeTestsV1(repoRoot, invocation);
}
