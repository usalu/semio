#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🖌️ The OS-owned complete Paint2dHost editing source gate. */
import { access } from "node:fs/promises";
import { planEditingTests } from "./🧪️tests/plan.ts";
import { runOwnedCommand } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { cmdBudgetMs } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("Paint2dHost editing test accepts no arguments");
    for (const args of await planEditingTests(this.root, this.repoRoot, access)) {
      await runOwnedCommand(process.execPath, args, this.repoRoot, "tool:owner", cmdBudgetMs(), { env: process.env });
    }
  }
}

await receiveScriptProcessInvocation(process.env, original => runScriptMain(new ScriptRouter(import.meta.dirname).register("test",TestScript), { invocation: original, defaultCommand: "test" }));
