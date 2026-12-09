import type { ScriptInvocation } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolve } from "node:path";
import { runNativeCargoTestsV1 } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { resolveTestLevel } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";

/** 🏃️ Runs the `TestScript` command under the caller's roots and invocation: the cargo unit suites; the fixture conformance case runs through the repository test platform. */
export async function runTestScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, segments: string[]): Promise<void> {
  const { rest } = resolveTestLevel(segments);
  await runNativeCargoTestsV1({ manifestPath: resolve(context.root, "Cargo.toml"), packages: ["semio-framework-expression"], cwd: context.root, extraArgs: rest });
}
