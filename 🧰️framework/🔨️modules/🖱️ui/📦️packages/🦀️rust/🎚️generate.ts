#!/usr/bin/env repo
import { receiveScriptProcessInvocation, runScriptMain, ScriptRouter } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../⚙️runtime/🏁️main/🟦️.ts";
import { GenerateAxesScript } from "../../🎚️axes/🏭️generate/🟦️.ts";

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(new ScriptRouter(import.meta.dirname).register("generate", GenerateAxesScript), { invocation: original }));
