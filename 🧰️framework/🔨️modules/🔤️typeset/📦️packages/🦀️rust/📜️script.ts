#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolve } from "node:path";
import { runNativeCargoTestsV1, runNativeCargoLintV1 } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { resolveTestLevel } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
/** 📜️ `@semio-tech/framework-typeset` — the one semio typesetting crate: cargo test and clippy gates. */

import { BundleScript, ScriptRouter } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runNativeCargoTestsV1({ manifestPath: resolve(this.root, "Cargo.toml"), packages: ["semio-framework-typeset"], cwd: this.root, extraArgs: rest });
  }
}

/** 🧹️Zero-warning clippy gate: `cargo clippy -p semio-framework-typeset --all-targets -- -D warnings`. */
class LintScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await runNativeCargoLintV1({manifestPath:resolve(this.root,"Cargo.toml"),packages:["semio-framework-typeset"],cwd:this.root,extraArgs:segments});
  }
}

const router = new ScriptRouter(import.meta.dirname).register("test", TestScript).register("lint", LintScript);

await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, ...({ defaultCommand: "test" }) }));
