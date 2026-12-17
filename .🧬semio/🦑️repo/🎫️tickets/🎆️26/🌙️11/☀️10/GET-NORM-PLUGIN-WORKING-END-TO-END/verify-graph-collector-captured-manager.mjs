import assert from "node:assert/strict";
import {createRequire,registerHooks,stripTypeScriptTypes} from "node:module";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const path=pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚀️launch/🟦️.ts")).href;
const hook=registerHooks({resolve(specifier,context,next) {
 if(context.parentURL===path&&specifier.endsWith("/🟨️.cjs"))throw Error("Collector environment must load through its declared executable source closure");
 return next(specifier,context);
},load(url,context,next) {
 if(url.endsWith(".ts"))return {format:"module",source:stripTypeScriptTypes(readFileSync(new URL(url),"utf8"),{mode:"transform",sourceUrl:url}),shortCircuit:true};
 return next(url,context);
}});
try {
 const {graphCollectorEnvironmentV1}=await import(path)
 const oracle=createRequire(pathToFileURL(resolve("collector-oracle.cjs")))("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs");
 const manager=oracle.selectedManagerV1("javascript");
 const managerEnvironment=Object.fromEntries(manager.hostEnvironment.map(key=>[key,"kept:"+key]));
 const result=graphCollectorEnvironmentV1({PATH:"path",HOME:"home",SEMIO_ORIGINAL_PROCESS_INVOCATION:"private",...managerEnvironment});
 assert.deepEqual(result,{SEMIO_CACHE_BACKGROUND:"1",PATH:"path",HOME:"home",...managerEnvironment});
 console.log("The collector preserved the selected manager environment and dropped the parent invocation.")
} finally {hook.deregister();}
