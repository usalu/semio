#!/usr/bin/env repo
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { testPythonV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import { runDeclaredRustBuildV1, runRepositoryCargoTests } from "../../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { receiveScriptProcessInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
/** 🧭️ `@semio-tech/repo-blockers-rs` router: `repo ./📜️script.ts build|test`. */
import { BundleScript, ScriptRouter } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

class BuildScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await runDeclaredRustBuildV1(this.repoRoot, "@semio-tech/repo-blockers-rs", this.root, this.invocation, segments);
  }
}

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runRepositoryCargoTests(["semio-framework-repo-blockers"], this.repoRoot, this.invocation, rest);
    const oracle = spawnSync(testPythonV1(), ["-I", join(import.meta.dirname, "..", "..", "🔮️oracles", "🐍️.py")], { encoding: "utf8" });
    if (oracle.status !== 0) throw new Error(`blockers oracle disagrees with 🧪️tests/🧫️fixtures/🔬️expected.json / Orakel weicht von 🧪️tests/🧫️fixtures/🔬️expected.json ab: ${oracle.stderr}`);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("build", BuildScript).register("test", TestScript);

await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
