#!/usr/bin/env repo
import { SyncScript } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts";
import { ScriptRouter } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import { runRepoScriptMain } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🧭️routing/🚪️entrypoint/🟦️.ts";

import { createNativeBuildCallerCapabilitiesV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";

const router = new ScriptRouter(import.meta.dirname).register("sync", SyncScript);
await runRepoScriptMain(router, import.meta.url, {
  freshCapabilities: async argv => createNativeBuildCallerCapabilitiesV1(router.repoRoot, ["dependencies", ...argv], "semio", process.env),
});

