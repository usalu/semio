#!/usr/bin/env repo
import { Script, ScriptRouter, createIssuedResourceControlV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import { runRepoScriptMain } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🧭️routing/🚪️entrypoint/🟦️.ts";
import { runRepositoryImageReclaimV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts";

class ReclaimIdleRustScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length) throw Error("The idle Rust image reclaim takes no arguments");
    const control = createIssuedResourceControlV1(this.invocation, "cache:reclaim-rust", 0);
    await runRepositoryImageReclaimV1({ repoRoot: this.repoRoot, invocation: this.invocation, control }, "rust");
  }
}
await runRepoScriptMain(new ScriptRouter(import.meta.dirname).register("reclaim", ReclaimIdleRustScript), import.meta.url);
