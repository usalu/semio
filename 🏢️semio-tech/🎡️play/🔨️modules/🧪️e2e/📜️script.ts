#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { ScriptRouter } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { TestScript, TestEnduserScript, TestFormsScript, TestStandardsScript, TestMatrixFormsScript, TestReleaseScript, TestReleaseNormRoutesScript, TestReleaseRoutingScript } from "./🟦️.ts";


const router = new ScriptRouter(import.meta.dir).register("test", TestScript).register("test-enduser",TestEnduserScript).register("test-forms",TestFormsScript).register("test-standards",TestStandardsScript).register("test-matrix-forms",TestMatrixFormsScript).register("test-release", TestReleaseScript).register("test-release-norm-routes", TestReleaseNormRoutesScript).register("test-release-routing", TestReleaseRoutingScript);
if (import.meta.main) await receiveScriptProcessInvocation(process.env, original => (router).run(process.argv.slice(2), original));
