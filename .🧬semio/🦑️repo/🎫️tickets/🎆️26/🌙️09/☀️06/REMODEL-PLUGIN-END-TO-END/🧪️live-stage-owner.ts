import * as plugin from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs";
import {discoverBuildOwnerAdmissionFactsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs";
import {readBuildOwnerRegistryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {readFileSync} from "node:fs"; import {fileURLToPath} from "node:url";
await plugin.libraryBootstrap;
const root=process.argv[2]??fileURLToPath(new URL("../../../../../../../",import.meta.url));
const registry=readBuildOwnerRegistryV1(JSON.parse(readFileSync(root+"/📋️build-owners.json","utf8")));
const owner=registry.owners.find(x=>x.name==="@semio-tech/framework-os-dev"); const target="stage-local-site-remodel-react-release";
const context={workspaceRoot:root,preparationControl:{advance:async()=>{}},selection:{kind:"tasks",tasks:[{project:owner.name,target,configuration:"release"}]}};
for(const mode of ["commands"])try {const result=await discoverBuildOwnerAdmissionFactsV1(owner,[target],registry,context,[],mode); console.log(JSON.stringify({mode,ok:true,keys:Object.keys(result)}));}catch(e){console.log(JSON.stringify({mode,ok:false,error:String(e),stack:e.stack?.split("\n").slice(0,4)}));}
