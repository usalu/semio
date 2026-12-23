#!/usr/bin/env repo
/** 📦️ forms forms Rust artifact package router. */
import { runArtifactRustPackageMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runOwnedVerifyScript } from "../../🧪️tests/🔬️rust-package-commands/🟦️.ts";
import { discoverFormsCaseOwners, discoverFormsCrates } from "../../🧪️tests/🔍️discovery/🟦️.ts";
import { relative, resolve } from "node:path";
import { orchestratorBudgetOpts, runCmd } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";

/** 🧪️ Executes the contracts owned by this component. */
class OwnedVerifyScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await runOwnedVerifyScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, segments);
  }
}
/** 🌵️ Runs every Forms test platform case: Rust subject, independent oracle and their parity. */
class CasesScript extends BundleScript {
  run(segments: string[]): void {
    const artifact = resolve(this.root, "../..");
    for (const owner of discoverFormsCaseOwners(artifact)) runCmd("repo", ["./🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📜️script.ts", "cases", relative(this.repoRoot, resolve(artifact, owner)), "exhaustive", "--facet", "parity", ...segments], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
  }
}
const router = new ScriptRouter(import.meta.dir).register("verify", OwnedVerifyScript).register("test-cases", CasesScript);
await runArtifactRustPackageMain(import.meta.dir, "semio-s-artifact-forms-forms", { packages: discoverFormsCrates(resolve(import.meta.dir, "../..")), snapshotSqliteTests:["../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"], commands: router });
