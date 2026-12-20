import { scriptInvocationEnvironment, type ScriptInvocation } from "@semio-tech/process/routing";
import { resolveTestLevel, testLevelBudgetMs } from "@semio-tech/process/test-budget";
import { resolve } from "node:path";
import { resolveTypescriptCompilerV1, runOwnedCommand } from "@semio-tech/process/execution";

/** 🏃️ Runs the `TestScript` command under the caller's roots and invocation. */
export async function runTestScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, segments: string[]): Promise<void> {
  resolveTestLevel(segments, "quick");
  const tests = [
    "✏️s/🔌️plugins/📏️layout/🧪️tests/🔬️typescript-package-commands/inventory.test.ts",
    "✏️s/🔌️plugins/📏️layout/🧪️tests/🔬️typescript-package-commands/behavior.test.ts",
  ].map(path => resolve(context.repoRoot, path));
  await runOwnedCommand(process.execPath, ["test", "--timeout", String(testLevelBudgetMs()), ...tests], context.repoRoot, "layout:typescript:behavior", testLevelBudgetMs(), {
    signal: context.invocation.control.signal,
    env: scriptInvocationEnvironment(context.invocation, process.env),
    onProgress: () => context.invocation.control.publish({ owner: context.invocation.policy.owner, command: "test", stage: "running" }),
  });
  await runOwnedCommand(process.execPath, [resolveTypescriptCompilerV1(context.repoRoot), "--noEmit", "--strict", "--skipLibCheck", "--resolveJsonModule", "--esModuleInterop", "--target", "ESNext", "--module", "ESNext", "--moduleResolution", "bundler", "--allowImportingTsExtensions", "--types", "bun", ...tests, import.meta.path], context.repoRoot, "layout:typescript:strict", testLevelBudgetMs(), {
    signal: context.invocation.control.signal,
    env: scriptInvocationEnvironment(context.invocation, process.env),
    onProgress: () => context.invocation.control.publish({ owner: context.invocation.policy.owner, command: "test", stage: "running" }),
  });
  console.log("layout ts ok");
}
