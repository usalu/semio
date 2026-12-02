#!/usr/bin/env repo
import { dirname, resolve } from "node:path";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { refreshStaleImageIfQuiescentV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔄️refresh/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";

/** 🔄️ Refreshes the leased Rust image without retiring its reusable artifacts. */
class RefreshNormCompilerImage extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw Error("No arguments accepted");
    const directory = dirname(repositoryCachePartitionRootDataV1(this.repoRoot, "rust"));
    const leaseDirectory = resolve(repositoryCachePartitionRootDataV1(this.repoRoot, "leases"), "data");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "compiler-image:refresh", 0);
    const outcome = await refreshStaleImageIfQuiescentV1({ directory, leaseDirectory, control });
    console.log(JSON.stringify(outcome));
    if (outcome.outcome !== "refreshed" || !outcome.cured) process.exitCode = 1;
  }
}

const router = new ScriptRouter(import.meta.dirname).register("refresh", RefreshNormCompilerImage);
await receiveScriptProcessInvocation(process.env, invocation => runScriptMain(router, { invocation }));
