import {existsSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {developmentRuntimeRoot,builtPluginModulesRootIn,readActivationReceipt} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
const root=process.cwd();
for(const profile of ["prototype","release"] as const){
 const runtime=developmentRuntimeRoot(root,"architect",profile,"react"),modules=builtPluginModulesRootIn(root,profile);
 let receipt:unknown;try{receipt=readActivationReceipt(join(runtime,"activation"));}catch(e){receipt=String(e)}
 console.log(JSON.stringify({profile,runtime,runtimeExists:existsSync(runtime),modules,modulesExist:existsSync(modules),moduleEntries:existsSync(modules)?readdirSync(modules).slice(0,20):[],receipt}));
}
