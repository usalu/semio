#!/usr/bin/env repo
import{resolve}from"node:path";
import{Script,ScriptRouter,receiveScriptProcessInvocation,runScriptMain,createIssuedResourceControlV1}from"../../../../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runNativeCargoTestsV1 } from "../../../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
/** ⚠️ Runs typed fault publication laws through their actual bounded Original package invocation. */
class TestScript extends Script{async run(args:string[]):Promise<void>{if(args.length)throw new Error("Job typed-fault publication native suite accepts no filters");const manifest=resolve(this.root,"Cargo.toml");await runNativeCargoTestsV1({manifestPath:manifest,packages:["semio-framework-job-fault-publication"],cwd:this.root});}}
const router=new ScriptRouter(import.meta.dirname).register("test-native",TestScript);
await receiveScriptProcessInvocation(process.env,original=>runScriptMain(router,{invocation:original,defaultCommand:"test-native"}));
