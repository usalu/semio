#!/usr/bin/env repo
import {resolve} from "node:path";
import {Script,ScriptRouter,receiveScriptProcessInvocation,runScriptMain,createIssuedResourceControlV1} from "../../../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runNativeCargoTestsV1 } from "../../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
/** 🧱️ Qualifies the window-scoped resource paging contract through its genuine compiler owner. */
class TestScript extends Script{async run(args:string[]):Promise<void>{await runNativeCargoTestsV1({manifestPath:resolve(this.root,"Cargo.toml"),packages:["semio-ui-contract-window-resource"],cwd:this.root,extraArgs:args});}}
const router=new ScriptRouter(import.meta.dirname).register("test-native",TestScript);
await receiveScriptProcessInvocation(process.env,original=>runScriptMain(router,{invocation:original,defaultCommand:"test-native"}));
