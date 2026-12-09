#!/usr/bin/env repo
import {resolve} from "node:path";
import {BundleScript,ScriptRouter,runScriptMain,receiveScriptProcessInvocation} from "@semio-tech/process/routing";
import {runStdioPreparationV1} from "../../../🧩️composition/🛠️prepare/🟦️.ts";

/** 🛠️ Runs only the tracked Stdio composition preparation commands. */
class StdioPreparationScript extends BundleScript{
 async run(segments:string[]):Promise<void>{if(!runStdioPreparationV1(segments,this.preparationRoot,resolve(this.preparationCheckoutPath(),"..")))throw Error("composition prepare|prepare-owner <owner>|prepare-catalog-definition required");}
}
const router=new ScriptRouter(import.meta.dir).register("composition",StdioPreparationScript);
await receiveScriptProcessInvocation(process.env,original=>runScriptMain(router,{invocation:original}));
