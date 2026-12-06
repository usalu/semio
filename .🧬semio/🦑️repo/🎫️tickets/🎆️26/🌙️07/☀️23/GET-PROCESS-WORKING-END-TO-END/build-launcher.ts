#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { runCanonicalGoBuild } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🐹️go-plan/🟦️.ts";
import { join } from "node:path";
const root = join(import.meta.dirname, "../../../../../../..");
await receiveScriptProcessInvocation(process.env, async original => {
  await runCanonicalGoBuild(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️packages/🐹️go/📦️main"), ["-o", join(import.meta.dirname, "🗑️generated/launcher-new/repo"), "."], { invocation: original, env: { ...process.env, GOWORK: join(root, "go.work") }, budgetMs: 600000, control: scriptCompilerAdmissionControlV1(original, "go:build", 0) });
});
