#!/usr/bin/env repo
import {BundleScript,ScriptRouter,receiveScriptProcessInvocation,runScriptMain} from "@semio-tech/process/routing";
import {scriptCompilerAdmissionControlV1} from "@semio-tech/process/compiler-capacity";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import schema from "../🧬️schema/🔣️.json";
import {preflightHubCadImportV1} from "../📦️dependencies/🟦️.ts";

/** 🔎️ Verifies the release CAD scenario import under real Hub dependency custody. */
class PreflightScript extends BundleScript{
 async run(args:string[]):Promise<void>{const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);if(args.length||authority.role!=="build-orchestration"||authority.original.buildMode!=="release"||!("selection" in authority.original)||authority.original.selection.slice(0,3).join("\0")!==["repo","run","os-hub-ts:cad-import-preflight"].join("\0"))throw Error("Exact release CAD import preflight Original required");await preflightHubCadImportV1(this.invocation,scriptCompilerAdmissionControlV1(this.invocation,"hub:cad-import-preflight",schema.definitions.Policy.const.importPreflightMilliseconds));console.log("authenticated-cad-import-preflight: ready");}
}
await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(new ScriptRouter(import.meta.dirname).register("preflight",PreflightScript),{invocation}));
