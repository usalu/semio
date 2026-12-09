#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🔺️ Runs the native mesh IO and semantic value laws through the canonical test owner. */
import {resolve} from "node:path";
import {BundleScript,ScriptRouter} from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runScriptMain} from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runNativeCargoTestsV1 } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import {resolveTestLevel} from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
class Native extends BundleScript {
 async run(segments:string[]):Promise<void>{
const{rest}=resolveTestLevel(segments);await runNativeCargoTestsV1({manifestPath:resolve(this.root,"Cargo.toml"),packages:["semio-framework-mesh-engine"],cwd:this.root,extraArgs:rest});}
}
await receiveScriptProcessInvocation(process.env, original => runScriptMain(new ScriptRouter(import.meta.dirname).register("test-native",Native), { invocation: original }));
