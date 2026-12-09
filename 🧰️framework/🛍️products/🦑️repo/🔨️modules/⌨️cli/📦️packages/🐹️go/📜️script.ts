#!/usr/bin/env repo
import { resolveTestLevel } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
/** 🧭️ Tests the Go repository implementation used by dashboard tasks. */
import { resolve } from "node:path";
import { goCoverageArgs, goLevelTestArgs, runCanonicalGoTests } from "../../../📚️library/📦️packages/🟦️typescript/🧪️testing/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runRepoScriptMain } from "../../../📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import { runRepositoryTestCommand } from "../../../📚️library/📦️packages/🟦️typescript/🧪️testing/🟦️.ts";

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { level, rest } = resolveTestLevel(segments);
    const tags = level === "exhaustive" ? ["-tags", "exhaustive"] : [];
    await runCanonicalGoTests(import.meta.dirname, [...tags, ...goLevelTestArgs(level), ...goCoverageArgs(this.repoRoot, import.meta.dirname), ...rest], this.invocation);
  }
}

class EntrypointSourceScript extends BundleScript {
 async run(): Promise<void> { await runRepositoryTestCommand(process.execPath,["test",resolve(import.meta.dirname,"../../🧪️tests/🚪️entrypoint/🟦️.ts")],{cwd:this.repoRoot}); }
}

const router = new ScriptRouter(import.meta.dirname).register("test", TestScript).register("test-entrypoint-source", EntrypointSourceScript);

await runRepoScriptMain(router, import.meta.url);
