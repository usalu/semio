/** ⏱️ Commands of the projected linework package. */
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { receiveScriptProcessInvocation, BundleScript, ScriptRouter, runScriptMain } from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { runAdmittedCargoCommandV1 } from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { buildBudgetMs } from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";

/** 📈️ Runs the optimized Rust benchmark and its Bun twin. */
class BenchScript extends BundleScript {
  async run(): Promise<void> {
    await runAdmittedCargoCommandV1(this.invocation, scriptCompilerAdmissionControlV1(this.invocation, "cargo:caller", 0), this.repoRoot, ["bench", "--manifest-path", resolve(this.root, "Cargo.toml"), "--bench", "projection"], this.repoRoot, process.env, buildBudgetMs());
    const bun = spawnSync(process.execPath, [resolve(this.root, "../../⏱️bench/🟦️.ts")], { stdio: "inherit" });
    if (bun.status !== 0) throw new Error(`Bun projection benchmark exited with ${bun.status}`);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("bench", BenchScript);

await receiveScriptProcessInvocation(process.env, (original) => runScriptMain(router, { invocation: original, defaultCommand: "bench" }));
